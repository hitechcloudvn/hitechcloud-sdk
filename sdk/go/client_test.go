package hitechcloud

import (
	"context"
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"net/http/httptest"
	"sync"
	"testing"
	"time"
)

type reply struct {
	status  int
	body    string
	headers map[string]string
}

type recorded struct {
	method, path, query, auth, ua string
	body                          map[string]interface{}
}

// fakeAPI replays queued replies and records requests.
func fakeAPI(t *testing.T, replies ...reply) (*httptest.Server, *[]recorded) {
	t.Helper()
	var mu sync.Mutex
	calls := []recorded{}
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		mu.Lock()
		defer mu.Unlock()
		raw, _ := io.ReadAll(r.Body)
		var body map[string]interface{}
		_ = json.Unmarshal(raw, &body)
		calls = append(calls, recorded{r.Method, r.URL.Path, r.URL.RawQuery, r.Header.Get("Authorization"), r.Header.Get("User-Agent"), body})
		if len(calls) > len(replies) {
			t.Errorf("unexpected request %s %s", r.Method, r.URL.Path)
			w.WriteHeader(500)
			return
		}
		rep := replies[len(calls)-1]
		for k, v := range rep.headers {
			w.Header().Set(k, v)
		}
		if rep.status == 0 {
			rep.status = 200
		}
		w.WriteHeader(rep.status)
		_, _ = io.WriteString(w, rep.body)
	}))
	t.Cleanup(srv.Close)
	return srv, &calls
}

func clearEnv(t *testing.T) {
	for _, k := range []string{EnvAPIURL, EnvToken, EnvRefreshToken, EnvUsername, EnvPassword} {
		t.Setenv(k, "")
	}
}

func newTestClient(t *testing.T, base string, opts ...ClientOption) *HiTechCloud {
	t.Helper()
	c, err := NewClient(append([]ClientOption{WithBaseURL(base + "/api")}, opts...)...)
	if err != nil {
		t.Fatal(err)
	}
	c.httpClient.sleep = func(time.Duration) {}
	return c
}

func TestResolveBaseURL(t *testing.T) {
	clearEnv(t)
	cases := map[string]string{
		"":                          ProductionURL,
		"ote":                       OTEURL,
		"legacy":                    LegacyURL,
		"MY":                        LegacyURL,
		"https://example.test/api/": "https://example.test/api",
	}
	for in, want := range cases {
		got, err := ResolveBaseURL(in)
		if err != nil || got != want {
			t.Errorf("ResolveBaseURL(%q) = %q, %v; want %q", in, got, err, want)
		}
	}
	if _, err := ResolveBaseURL("nope"); err == nil {
		t.Error("expected error for invalid URL")
	}
	t.Setenv(EnvAPIURL, "ote")
	if got, _ := ResolveBaseURL(""); got != OTEURL {
		t.Errorf("env preset: got %q", got)
	}
}

func TestEnvTokenPathAndUserAgent(t *testing.T) {
	clearEnv(t)
	srv, calls := fakeAPI(t, reply{body: `{"ticket":{}}`})
	t.Setenv(EnvToken, "hbuat_env")
	c := newTestClient(t, srv.URL)
	if _, err := c.Support.GetTicket("42"); err != nil {
		t.Fatal(err)
	}
	got := (*calls)[0]
	if got.path != "/api/tickets/42" || got.auth != "Bearer hbuat_env" || got.ua != UserAgent {
		t.Errorf("unexpected request %+v", got)
	}
}

func TestRetryGetOn503WithRetryAfter(t *testing.T) {
	clearEnv(t)
	srv, calls := fakeAPI(t,
		reply{status: 503, body: `{"error":"busy"}`, headers: map[string]string{"Retry-After": "2"}},
		reply{status: 502, body: `{}`},
		reply{body: `{"services":[]}`},
	)
	c := newTestClient(t, srv.URL, WithToken("t"))
	var sleeps []time.Duration
	c.httpClient.sleep = func(d time.Duration) { sleeps = append(sleeps, d) }
	c.httpClient.random = func() float64 { return 0.5 }
	if _, err := c.Services.List(nil); err != nil {
		t.Fatal(err)
	}
	if len(*calls) != 3 || sleeps[0] != 2*time.Second || sleeps[1] != 750*time.Millisecond {
		t.Errorf("calls=%d sleeps=%v", len(*calls), sleeps)
	}
}

func TestNoRetryForPostAndRateLimitCap(t *testing.T) {
	clearEnv(t)
	srv, calls := fakeAPI(t,
		reply{status: 503, body: `{"error":"down"}`},
		reply{status: 429, body: `{"error":["to_many_requests"]}`, headers: map[string]string{"Retry-After": "3600"}},
	)
	c := newTestClient(t, srv.URL, WithToken("t"))
	_, err := c.Support.CreateTicket(map[string]interface{}{})
	var se *ServerError
	if !errors.As(err, &se) || len(*calls) != 1 {
		t.Fatalf("expected one ServerError call, got %v (%d calls)", err, len(*calls))
	}
	_, err = c.Users.GetDetails()
	var rl *RateLimitError
	if !errors.As(err, &rl) || rl.RetryAfter != 3600 || rl.Message != "to_many_requests" || len(*calls) != 2 {
		t.Fatalf("expected RateLimitError, got %v", err)
	}
	if StatusCodeOf(err) != 429 {
		t.Errorf("StatusCodeOf = %d", StatusCodeOf(err))
	}
}

func TestLazyLoginAndRefreshOnce(t *testing.T) {
	clearEnv(t)
	srv, calls := fakeAPI(t,
		reply{body: `{"token":"jwt1","refresh":"r1"}`},
		reply{status: 401, body: `{"error":["invalid_token"]}`},
		reply{body: `{"token":"jwt2","refresh":"r2"}`},
		reply{body: `{"client":{"id":1}}`},
	)
	t.Setenv(EnvUsername, "u@example.com")
	t.Setenv(EnvPassword, "p")
	c := newTestClient(t, srv.URL)
	if _, err := c.Users.GetDetails(); err != nil {
		t.Fatal(err)
	}
	cs := *calls
	if cs[0].path != "/api/login" || cs[0].body["username"] != "u@example.com" || cs[0].auth != "" {
		t.Errorf("login call %+v", cs[0])
	}
	if cs[2].path != "/api/token" || cs[2].query != "refresh_token=r1" || cs[3].auth != "Bearer jwt2" {
		t.Errorf("refresh flow %+v %+v", cs[2], cs[3])
	}
	if c.RefreshToken() != "r2" {
		t.Errorf("refresh token %q", c.RefreshToken())
	}
}

func TestRefreshDoesNotLoopAndPATNotRefreshed(t *testing.T) {
	clearEnv(t)
	srv, calls := fakeAPI(t,
		reply{status: 401, body: `{"error":"unauthorized"}`},
		reply{body: `{"token":"jwt2","refresh":"r2"}`},
		reply{status: 401, body: `{"error":"unauthorized"}`},
		reply{status: 401, body: `{"error":"invalid_token"}`},
	)
	c := newTestClient(t, srv.URL, WithToken("jwt1"), WithRefreshToken("r1"))
	_, err := c.Users.GetDetails()
	var ae *AuthenticationError
	if !errors.As(err, &ae) || len(*calls) != 3 {
		t.Fatalf("expected AuthenticationError after 3 calls, got %v (%d)", err, len(*calls))
	}
	pat := newTestClient(t, srv.URL, WithToken("hbuat_x"))
	if _, err := pat.Users.GetDetails(); !errors.As(err, &ae) || len(*calls) != 4 {
		t.Fatalf("PAT must not refresh: %v (%d)", err, len(*calls))
	}
}

func TestTwoFactor(t *testing.T) {
	clearEnv(t)
	srv, calls := fakeAPI(t,
		reply{status: 401, body: `{"error":["2fa_required"]}`},
		reply{body: `{"mfa_required":true,"mfa_token":"abc"}`},
		reply{body: `{"token":"jwt","refresh":"r"}`},
	)
	c := newTestClient(t, srv.URL)
	_, err := c.Login("u@example.com", "p")
	var tfa *TwoFactorRequiredError
	if !errors.As(err, &tfa) {
		t.Fatalf("expected TwoFactorRequiredError, got %v", err)
	}
	c2 := newTestClient(t, srv.URL, WithTwoFactor(func(map[string]interface{}) (string, error) { return "123456", nil }))
	if _, err := c2.Login("u@example.com", "p"); err != nil {
		t.Fatal(err)
	}
	second := (*calls)[2].body
	if second["code"] != "123456" || second["mfa"] != "123456" || second["mfa_token"] != "abc" || c2.Token() != "jwt" {
		t.Errorf("second step body %+v", second)
	}
}

func TestPaginateAndNotFound(t *testing.T) {
	clearEnv(t)
	srv, calls := fakeAPI(t,
		reply{body: `{"tickets":[{"id":1},{"id":2}],"page":{"current":0,"total":2}}`},
		reply{body: `{"tickets":[{"id":3}],"page":{"current":1,"total":2}}`},
		reply{status: 404, body: `{"error":["not_found"]}`},
	)
	c := newTestClient(t, srv.URL, WithToken("t"))
	n := 0
	if err := c.Paginate(context.Background(), "/tickets", "tickets", nil, func(interface{}) error { n++; return nil }); err != nil || n != 3 {
		t.Fatalf("paginate n=%d err=%v", n, err)
	}
	if (*calls)[0].query != "page=0" || len(*calls) != 2 {
		t.Errorf("paginate calls %+v", *calls)
	}
	_, err := c.Services.Get(1)
	var nf *NotFoundError
	if !errors.As(err, &nf) || nf.StatusCode != 404 {
		t.Fatalf("expected NotFoundError, got %v", err)
	}
}

func TestLogoutClearsTokens(t *testing.T) {
	clearEnv(t)
	srv, _ := fakeAPI(t, reply{body: `{"status":true}`})
	c := newTestClient(t, srv.URL, WithToken("jwt"), WithRefreshToken("r"))
	if _, err := c.Logout(); err != nil {
		t.Fatal(err)
	}
	if c.Token() != "" || c.RefreshToken() != "" {
		t.Error("tokens not cleared")
	}
}
