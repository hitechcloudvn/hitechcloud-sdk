using System.Net;
using System.Text;
using Xunit;

namespace HiTechCloud.SDK.Tests
{
    internal sealed class StubHandler : HttpMessageHandler
    {
        private readonly Queue<(int Status, string Body, string? RetryAfter)> _replies = new();
        public List<HttpRequestMessage> Requests { get; } = new();
        public List<string?> Bodies { get; } = new();

        public StubHandler Reply(int status, string body, string? retryAfter = null)
        {
            _replies.Enqueue((status, body, retryAfter));
            return this;
        }

        protected override async Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken cancellationToken)
        {
            Requests.Add(request);
            Bodies.Add(request.Content == null ? null : await request.Content.ReadAsStringAsync(cancellationToken));
            var (status, body, retryAfter) = _replies.Dequeue();
            var response = new HttpResponseMessage((HttpStatusCode)status) { Content = new StringContent(body, Encoding.UTF8, "application/json") };
            if (retryAfter != null) response.Headers.TryAddWithoutValidation("Retry-After", retryAfter);
            return response;
        }
    }

    public class TransportTests
    {
        private static HiTechCloudClient Client(StubHandler handler, string? token = "hbuat_x")
        {
            var c = new HiTechCloudClient(token, "legacy", handler: handler);
            c.Http.Delay = _ => Task.CompletedTask;
            return c;
        }

        [Fact]
        public void ResolvesPresets()
        {
            Assert.Equal("https://ote.hitechcloud.vn/api", HiTechCloudClient.ResolveBaseUrl("ote"));
            Assert.Equal("https://api.hitechcloud.vn/api", HiTechCloudClient.ResolveBaseUrl("legacy"));
            Assert.Equal("https://example.test/api", HiTechCloudClient.ResolveBaseUrl("https://example.test/api/"));
            Assert.Throws<ArgumentException>(() => HiTechCloudClient.ResolveBaseUrl("nope"));
        }

        [Fact]
        public async Task PathsHaveNoApiPrefix()
        {
            var h = new StubHandler().Reply(200, "{\"ticket\":{}}");
            await Client(h).Support.TicketAsync("42");
            Assert.Equal("https://api.hitechcloud.vn/api/tickets/42", h.Requests[0].RequestUri!.ToString());
            Assert.Equal("Bearer hbuat_x", h.Requests[0].Headers.Authorization!.ToString());
            Assert.StartsWith("hitechcloud-sdk-csharp/", h.Requests[0].Headers.UserAgent.ToString());
        }

        [Fact]
        public async Task RetriesGetButNotPost()
        {
            var h = new StubHandler().Reply(503, "{\"error\":\"busy\"}", "1").Reply(200, "{\"services\":[]}").Reply(503, "{\"error\":\"down\"}");
            var c = Client(h);
            var result = await c.RequestAsync("GET", "/service");
            Assert.True(result.ContainsKey("services"));
            await Assert.ThrowsAsync<ServerException>(() => c.RequestAsync("POST", "/tickets", new { }));
            Assert.Equal(3, h.Requests.Count);
        }

        [Fact]
        public async Task RateLimitBeyondCap()
        {
            var h = new StubHandler().Reply(429, "{\"error\":[\"to_many_requests\"]}", "3600");
            var e = await Assert.ThrowsAsync<RateLimitException>(() => Client(h).RequestAsync("GET", "/details"));
            Assert.Equal(3600, e.RetryAfter);
            Assert.Equal("to_many_requests", e.Message);
        }

        [Fact]
        public async Task RefreshesOnceOn401()
        {
            var h = new StubHandler()
                .Reply(200, "{\"token\":\"jwt1\",\"refresh\":\"r1\"}")
                .Reply(401, "{\"error\":[\"invalid_token\"]}")
                .Reply(200, "{\"token\":\"jwt2\",\"refresh\":\"r2\"}")
                .Reply(200, "{\"client\":{}}");
            var c = Client(h, null);
            await c.LoginAsync("u@example.com", "p");
            var details = await c.RequestAsync("GET", "/details");
            Assert.True(details.ContainsKey("client"));
            Assert.Equal("https://api.hitechcloud.vn/api/token?refresh_token=r1", h.Requests[2].RequestUri!.ToString());
            Assert.Equal("Bearer jwt2", h.Requests[3].Headers.Authorization!.ToString());
            Assert.Equal("r2", c.Http.RefreshToken);
        }

        [Fact]
        public async Task TwoFactor()
        {
            var h = new StubHandler().Reply(401, "{\"error\":[\"2fa_required\"]}");
            await Assert.ThrowsAsync<TwoFactorRequiredException>(() => Client(h, null).LoginAsync("u@example.com", "p"));

            var h2 = new StubHandler().Reply(200, "{\"mfa_required\":true,\"mfa_token\":\"abc\"}").Reply(200, "{\"token\":\"jwt\",\"refresh\":\"r\"}");
            var c = Client(h2, null);
            c.Http.TwoFactorHandler = _ => "123456";
            await c.LoginAsync("u@example.com", "p");
            Assert.Contains("\"mfa\":\"123456\"", h2.Bodies[1]);
            Assert.Contains("\"mfa_token\":\"abc\"", h2.Bodies[1]);
            Assert.Equal("jwt", c.Http.Token);
        }

        [Fact]
        public async Task RemappedEndpointsFollowTheSpec()
        {
            var h = new StubHandler();
            for (var i = 0; i < 13; i++) h.Reply(200, "{\"success\":true}");
            var c = Client(h);
            await c.Domains.SyncDomainAsync(7);
            await c.Domains.EmailForwardingAsync(7);
            await c.Domains.UpdateEmailForwardingAsync(7, new Dictionary<string, object> { ["from"] = "a@x.vn", ["to"] = "b@y.vn" });
            await c.Domains.AvailabilityAsync("example.vn");
            await c.DnsManage.CreateDnssecAsync(7, new Dictionary<string, object> { ["flags"] = "257" });
            await c.DnsManage.DeleteDnssecAsync(7, "k1");
            await c.BareMetal.UpdateIpAsync(5, "10", new Dictionary<string, object> { ["domain"] = "h.example.vn" });
            await c.BareMetal.PowerAsync(5, "on");
            await c.BareMetal.PowerAsync(5, "SHUTDOWN");
            await c.BareMetal.PowerAsync(5, "restart");
            await c.Hosting.BandwidthGraphsAsync(5);
            await c.CloudInstance.InterfaceIpsAsync(5, 9, "eth0");
            await c.AiFactory.UpdateTemplateAsync(5, 3, new Dictionary<string, object> { ["name"] = "t" });
            var want = new[]
            {
                ("POST", "/api/domain/7/sync"), ("GET", "/api/domain/7/emforwarding"), ("PUT", "/api/domain/7/emforwarding"),
                ("POST", "/api/domain/lookup"), ("PUT", "/api/domain/7/dnssec"), ("DELETE", "/api/domain/7/dnssec/k1"),
                ("POST", "/api/service/5/ips/10"), ("POST", "/api/service/5/poweron"), ("POST", "/api/service/5/poweroff"),
                ("POST", "/api/service/5/reboot"), ("GET", "/api/service/5/bandwidth"), ("GET", "/api/service/5/vms/9/ips?iface=eth0"),
                ("POST", "/api/service/5/templates/3/update"),
            };
            Assert.Equal(want.Length, h.Requests.Count);
            for (var i = 0; i < want.Length; i++)
            {
                Assert.Equal(want[i].Item1, h.Requests[i].Method.Method);
                Assert.Equal(want[i].Item2, h.Requests[i].RequestUri!.PathAndQuery);
            }
            Assert.Contains("\"name\":\"example.vn\"", h.Bodies[3]);
        }

        [Fact]
        public async Task UnavailableEndpointsFailWithoutRequest()
        {
            var h = new StubHandler();
            var c = Client(h);
#pragma warning disable CS0618 // obsolete members are exercised on purpose
            var e = await Assert.ThrowsAsync<EndpointNotAvailableException>(() => c.ProxmoxBackup.PbsAsync(5));
            Assert.Contains("not available in the HiTechCloud User API", e.Message);
            await Assert.ThrowsAsync<EndpointNotAvailableException>(() => c.CloudInstance.DiskUsageAsync(5, 9));
            await Assert.ThrowsAsync<EndpointNotAvailableException>(() => c.CloudInstance.AddVmIpAsync(5, 9, new Dictionary<string, object>()));
            await Assert.ThrowsAsync<EndpointNotAvailableException>(() => c.CloudService.SetHostnameAsync(5, 9, new Dictionary<string, object>()));
            await Assert.ThrowsAsync<EndpointNotAvailableException>(() => c.EmailMfaV2.StatusAsync("client", 1));
            await Assert.ThrowsAsync<EndpointNotAvailableException>(() => c.PasskeyV2.StatusAsync("client", 1));
            await Assert.ThrowsAsync<EndpointNotAvailableException>(() => c.Vneidekyc.ClientStatusAsync(1));
#pragma warning restore CS0618
            Assert.True(typeof(HiTechCloudException).IsAssignableFrom(typeof(EndpointNotAvailableException)));
            await Assert.ThrowsAsync<ArgumentException>(() => c.BareMetal.PowerAsync(5, "explode"));
            await Assert.ThrowsAsync<ArgumentException>(() => c.DnsManage.DeleteDnssecAsync(7));
            Assert.Empty(h.Requests);
        }
    }
}
