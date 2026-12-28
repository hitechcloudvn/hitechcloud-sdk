package vn.hitechcloud.sdk;

import com.sun.net.httpserver.HttpServer;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.Test;

import java.io.IOException;
import java.io.OutputStream;
import java.net.InetSocketAddress;
import java.nio.charset.StandardCharsets;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.List;
import java.util.Map;

import static org.junit.jupiter.api.Assertions.*;

class HiTechCloudClientTest {
    private HttpServer server;
    private final Deque<String[]> replies = new ArrayDeque<>();
    private final List<String[]> calls = new ArrayList<>();

    /** reply = {status, body, retryAfter-or-null}; call = {method, path?query, authorization, user-agent, body}. */
    private String start() throws IOException {
        server = HttpServer.create(new InetSocketAddress("127.0.0.1", 0), 0);
        server.createContext("/", exchange -> {
            String q = exchange.getRequestURI().getRawQuery();
            calls.add(new String[] {
                exchange.getRequestMethod(),
                exchange.getRequestURI().getPath() + (q == null ? "" : "?" + q),
                String.valueOf(exchange.getRequestHeaders().getFirst("Authorization")),
                exchange.getRequestHeaders().getFirst("User-Agent"),
                new String(exchange.getRequestBody().readAllBytes(), StandardCharsets.UTF_8),
            });
            String[] r = replies.poll();
            if (r == null) r = new String[] {"500", "{}", null};
            if (r[2] != null) exchange.getResponseHeaders().add("Retry-After", r[2]);
            byte[] body = r[1].getBytes(StandardCharsets.UTF_8);
            exchange.sendResponseHeaders(Integer.parseInt(r[0]), body.length);
            try (OutputStream os = exchange.getResponseBody()) {
                os.write(body);
            }
        });
        server.start();
        return "http://127.0.0.1:" + server.getAddress().getPort() + "/api";
    }

    @AfterEach
    void stop() {
        if (server != null) server.stop(0);
    }

    @Test
    void resolvesPresets() {
        assertEquals("https://ote.hitechcloud.vn/api", HiTechCloudClient.resolveBaseUrl("ote"));
        assertEquals("https://api.hitechcloud.vn/api", HiTechCloudClient.resolveBaseUrl("legacy"));
        assertEquals("https://example.test/api", HiTechCloudClient.resolveBaseUrl("https://example.test/api/"));
        assertEquals("https://example.test/api", HiTechCloudClient.resolveBaseUrl("https://example.test/api" + "/".repeat(10_000)));
        assertThrows(IllegalArgumentException.class, () -> HiTechCloudClient.resolveBaseUrl("nope"));
    }

    @Test
    void pathsHaveNoApiPrefixAndSendUserAgent() throws Exception {
        String base = start();
        replies.add(new String[] {"200", "{\"ticket\":{}}", null});
        new HiTechCloudClient("hbuat_x", base, 5, 3).request("GET", "/tickets/42", null, null);
        assertEquals("/api/tickets/42", calls.get(0)[1]);
        assertEquals("Bearer hbuat_x", calls.get(0)[2]);
        assertTrue(calls.get(0)[3].startsWith("hitechcloud-sdk-java/"));
    }

    @Test
    void retriesGetOn503ButNotPost() throws Exception {
        String base = start();
        replies.add(new String[] {"503", "{\"error\":\"busy\"}", "0"});
        replies.add(new String[] {"200", "{\"services\":[]}", null});
        replies.add(new String[] {"503", "{\"error\":\"down\"}", "0"});
        HiTechCloudClient c = new HiTechCloudClient("hbuat_x", base, 5, 3);
        assertTrue(c.request("GET", "/service", null, null).containsKey("services"));
        assertThrows(ServerException.class, () -> c.request("POST", "/tickets", Map.of("a", "b"), null));
        assertEquals(3, calls.size());
    }

    @Test
    void rateLimitBeyondCapIsNotWaited() throws Exception {
        String base = start();
        replies.add(new String[] {"429", "{\"error\":[\"to_many_requests\"]}", "3600"});
        HiTechCloudClient c = new HiTechCloudClient("hbuat_x", base, 5, 3);
        RateLimitException e = assertThrows(RateLimitException.class, () -> c.request("GET", "/details", null, null));
        assertEquals(3600, e.getRetryAfter());
        assertEquals("to_many_requests", e.getMessage());
        assertEquals(1, calls.size());
    }

    @Test
    void refreshesOnceOn401() throws Exception {
        String base = start();
        replies.add(new String[] {"200", "{\"token\":\"jwt1\",\"refresh\":\"r1\"}", null});
        replies.add(new String[] {"401", "{\"error\":[\"invalid_token\"]}", null});
        replies.add(new String[] {"200", "{\"token\":\"jwt2\",\"refresh\":\"r2\"}", null});
        replies.add(new String[] {"200", "{\"client\":{}}", null});
        HiTechCloudClient c = new HiTechCloudClient("unused", base, 5, 3);
        c.login("u@example.com", "p");
        assertTrue(c.request("GET", "/details", null, null).containsKey("client"));
        assertEquals("/api/token?refresh_token=r1", calls.get(2)[1]);
        assertEquals("Bearer jwt2", calls.get(3)[2]);
        assertEquals("r2", c.getRefreshToken());
    }

    @Test
    void twoFactorRequiredWithoutCode() throws Exception {
        String base = start();
        replies.add(new String[] {"401", "{\"error\":[\"2fa_required\"]}", null});
        HiTechCloudClient c = new HiTechCloudClient("unused", base, 5, 3);
        assertThrows(TwoFactorRequiredException.class, () -> c.login("u@example.com", "p"));
    }

    @Test
    void exceptionHierarchy() {
        assertTrue(HiTechCloudException.class.isAssignableFrom(AuthenticationException.class));
        assertTrue(AuthenticationException.class.isAssignableFrom(TwoFactorRequiredException.class));
    }

    private HiTechCloudClient okClient(int n) throws Exception {
        String base = start();
        for (int i = 0; i < n; i++) replies.add(new String[] {"200", "{\"success\":true}", null});
        return new HiTechCloudClient("hbuat_x", base, 5, 0);
    }

    @Test
    void remappedEndpointsFollowTheSpec() throws Exception {
        HiTechCloudClient c = okClient(13);
        c.domains().syncDomain(7);
        c.domains().emailForwarding(7);
        c.domains().updateEmailForwarding(7, Map.of("from", "a@x.vn", "to", "b@y.vn"));
        c.domains().availability("example.vn");
        c.dnsManage().createDnssec(7, Map.of("flags", "257"));
        c.dnsManage().deleteDnssec(7, "k1");
        c.bareMetal().updateIp(5, "10", Map.of("domain", "h.example.vn"));
        c.bareMetal().power(5, "on", null);
        c.bareMetal().power(5, "SHUTDOWN", null);
        c.bareMetal().power(5, "restart", null);
        c.hosting().bandwidthGraphs(5);
        c.cloudInstance().interfaceIps(5, 9, "eth0");
        c.aiFactory().updateTemplate(5, 3, Map.of("name", "t"));
        String[][] want = {
            {"POST", "/api/domain/7/sync"},
            {"GET", "/api/domain/7/emforwarding"},
            {"PUT", "/api/domain/7/emforwarding"},
            {"POST", "/api/domain/lookup"},
            {"PUT", "/api/domain/7/dnssec"},
            {"DELETE", "/api/domain/7/dnssec/k1"},
            {"POST", "/api/service/5/ips/10"},
            {"POST", "/api/service/5/poweron"},
            {"POST", "/api/service/5/poweroff"},
            {"POST", "/api/service/5/reboot"},
            {"GET", "/api/service/5/bandwidth"},
            {"GET", "/api/service/5/vms/9/ips?iface=eth0"},
            {"POST", "/api/service/5/templates/3/update"},
        };
        assertEquals(want.length, calls.size());
        for (int i = 0; i < want.length; i++) {
            assertEquals(want[i][0], calls.get(i)[0], want[i][1]);
            assertEquals(want[i][1], calls.get(i)[1]);
        }
        assertTrue(calls.get(3)[4].contains("\"name\":\"example.vn\""), calls.get(3)[4]);
    }

    @Test
    @SuppressWarnings("deprecation")
    void unavailableEndpointsThrowWithoutRequest() throws Exception {
        HiTechCloudClient c = okClient(0);
        EndpointNotAvailableException e = assertThrows(EndpointNotAvailableException.class, () -> c.proxmoxBackup().pbs(5));
        assertTrue(e.getMessage().contains("not available in the HiTechCloud User API"), e.getMessage());
        assertThrows(EndpointNotAvailableException.class, () -> c.cloudInstance().diskUsage(5, 9));
        assertThrows(EndpointNotAvailableException.class, () -> c.cloudInstance().setVmRdns(5, 9, Map.of()));
        assertThrows(EndpointNotAvailableException.class, () -> c.cloudInstance().addVmIp(5, 9, Map.of()));
        assertThrows(EndpointNotAvailableException.class, () -> c.cloudService().setHostname(5, 9, Map.of()));
        assertThrows(EndpointNotAvailableException.class, () -> c.emailMfaV2().send(Map.of()));
        assertThrows(EndpointNotAvailableException.class, () -> c.passkeyV2().status("client", 1));
        assertThrows(EndpointNotAvailableException.class, () -> c.vneidekyc().clientStatus(1));
        assertTrue(HiTechCloudException.class.isAssignableFrom(EndpointNotAvailableException.class));
        assertThrows(IllegalArgumentException.class, () -> c.bareMetal().power(5, "explode", null));
        assertThrows(IllegalArgumentException.class, () -> c.dnsManage().deleteDnssec(7));
        assertEquals(0, calls.size());
    }
}
