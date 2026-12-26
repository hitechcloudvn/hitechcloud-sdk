package hitechcloud

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"math"
	"math/rand"
	"net/http"
	"net/url"
	"strconv"
	"strings"
	"sync"
	"time"
)

var retryableStatus = map[int]bool{429: true, 502: true, 503: true, 504: true}

func isIdempotent(method string) bool {
	return method == http.MethodGet || method == http.MethodHead || method == http.MethodOptions
}

// ParseRetryAfter parses a Retry-After header (seconds or HTTP date) into a duration.
func ParseRetryAfter(value string, now time.Time) (time.Duration, bool) {
	value = strings.TrimSpace(value)
	if value == "" {
		return 0, false
	}
	if secs, err := strconv.ParseFloat(value, 64); err == nil && secs >= 0 {
		return time.Duration(secs * float64(time.Second)), true
	}
	if t, err := http.ParseTime(value); err == nil {
		d := t.Sub(now)
		if d < 0 {
			d = 0
		}
		return d, true
	}
	return 0, false
}

type rawResponse struct {
	status  int
	headers http.Header
	body    []byte
	data    map[string]interface{}
}

// HTTPClient is the authenticated transport shared by all resources: timeout, bounded
// retries (429 for any method; 502/503/504 and network errors for GET/HEAD only),
// lazy password login, one refresh on 401.
type HTTPClient struct {
	baseURL       string
	httpClient    *http.Client
	userAgent     string
	maxRetries    int
	baseDelay     time.Duration
	maxRetryDelay time.Duration
	sleep         func(time.Duration)
	random        func() float64

	mu           sync.Mutex
	token        string
	refreshToken string
	username     string
	password     string
	twoFactor    TwoFactorHandler
}

func newHTTPClient(cfg *clientConfig) *HTTPClient {
	hc := cfg.httpClient
	if hc == nil {
		hc = &http.Client{Timeout: cfg.timeout}
	}
	ua := UserAgent
	if cfg.userAgent != "" {
		ua += " " + cfg.userAgent
	}
	return &HTTPClient{
		baseURL:       cfg.baseURL,
		httpClient:    hc,
		userAgent:     ua,
		maxRetries:    cfg.maxRetries,
		baseDelay:     500 * time.Millisecond,
		maxRetryDelay: cfg.maxRetryDelay,
		sleep:         time.Sleep,
		random:        rand.Float64,
		token:         cfg.token,
		refreshToken:  cfg.refreshToken,
		username:      cfg.username,
		password:      cfg.password,
		twoFactor:     cfg.twoFactor,
	}
}

// SetToken replaces the bearer token.
func (c *HTTPClient) SetToken(token string) {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.token = token
}

// ClearToken removes the bearer and refresh tokens.
func (c *HTTPClient) ClearToken() {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.token, c.refreshToken = "", ""
}

func (c *HTTPClient) currentToken() string {
	c.mu.Lock()
	defer c.mu.Unlock()
	return c.token
}

func (c *HTTPClient) backoff(attempt int) time.Duration {
	exp := math.Min(float64(c.maxRetryDelay), float64(c.baseDelay)*math.Pow(2, float64(attempt)))
	return time.Duration(exp/2 + c.random()*exp/2)
}

// send performs one logical request with retries. token == nil uses the stored token;
// a pointer to "" sends no Authorization header.
func (c *HTTPClient) send(ctx context.Context, method, path string, body interface{}, params map[string]string, token *string) (*rawResponse, error) {
	var payload []byte
	if body != nil {
		var err error
		if payload, err = json.Marshal(body); err != nil {
			return nil, fmt.Errorf("hitechcloud: marshal body: %w", err)
		}
	}
	u := c.baseURL + path
	if len(params) > 0 {
		q := url.Values{}
		for k, v := range params {
			q.Set(k, v)
		}
		u += "?" + q.Encode()
	}
	bearer := c.currentToken()
	if token != nil {
		bearer = *token
	}
	idempotent := isIdempotent(method)
	for attempt := 0; ; attempt++ {
		var reader io.Reader
		if payload != nil {
			reader = bytes.NewReader(payload)
		}
		req, err := http.NewRequestWithContext(ctx, method, u, reader)
		if err != nil {
			return nil, fmt.Errorf("hitechcloud: create request: %w", err)
		}
		req.Header.Set("Accept", "application/json")
		req.Header.Set("User-Agent", c.userAgent)
		if payload != nil {
			req.Header.Set("Content-Type", "application/json")
		}
		if bearer != "" {
			req.Header.Set("Authorization", "Bearer "+bearer)
		}
		resp, err := c.httpClient.Do(req)
		if err != nil {
			if idempotent && attempt < c.maxRetries && ctx.Err() == nil {
				c.sleep(c.backoff(attempt))
				continue
			}
			var netErr interface{ Timeout() bool }
			timeout := errors.As(err, &netErr) && netErr.Timeout()
			return nil, &NetworkError{HiTechCloudError: HiTechCloudError{Message: err.Error()}, Timeout: timeout, Err: err}
		}
		respBody, readErr := io.ReadAll(resp.Body)
		resp.Body.Close()
		if readErr != nil {
			return nil, &NetworkError{HiTechCloudError: HiTechCloudError{Message: readErr.Error()}, Err: readErr}
		}
		if retryableStatus[resp.StatusCode] && attempt < c.maxRetries && (resp.StatusCode == 429 || idempotent) {
			delay, ok := ParseRetryAfter(resp.Header.Get("Retry-After"), time.Now())
			if !ok {
				delay = c.backoff(attempt)
			}
			if delay <= c.maxRetryDelay {
				c.sleep(delay)
				continue
			}
		}
		raw := &rawResponse{status: resp.StatusCode, headers: resp.Header, body: respBody}
		raw.data = decodeObject(respBody)
		return raw, nil
	}
}

func decodeObject(body []byte) map[string]interface{} {
	if len(bytes.TrimSpace(body)) == 0 {
		return map[string]interface{}{}
	}
	var v interface{}
	if err := json.Unmarshal(body, &v); err != nil {
		return map[string]interface{}{"data": string(body)}
	}
	if m, ok := v.(map[string]interface{}); ok {
		return m
	}
	return map[string]interface{}{"data": v}
}

func unwrap(raw *rawResponse) (map[string]interface{}, error) {
	if raw.status >= 400 {
		retryAfter := 0
		if d, ok := ParseRetryAfter(raw.headers.Get("Retry-After"), time.Now()); ok {
			retryAfter = int(math.Ceil(d.Seconds()))
		} else if d, ok := ParseRetryAfter(raw.headers.Get("X-RateLimit-Reset"), time.Now()); ok && d <= 24*time.Hour {
			retryAfter = int(math.Ceil(d.Seconds()))
		}
		return nil, mapError(raw.status, raw.data, raw.body, retryAfter)
	}
	return raw.data, nil
}

// Do sends an authenticated request. path has no "/api" prefix, e.g. "/details".
// It logs in lazily when credentials are configured and refreshes once on 401.
func (c *HTTPClient) Do(ctx context.Context, method, path string, body interface{}, params map[string]string) (map[string]interface{}, error) {
	if err := c.ensureToken(ctx); err != nil {
		return nil, err
	}
	used := c.currentToken()
	raw, err := c.send(ctx, method, path, body, params, nil)
	if err != nil {
		return nil, err
	}
	if raw.status == http.StatusUnauthorized {
		ok, rerr := c.recoverAuth(ctx, used)
		if rerr != nil {
			return nil, rerr
		}
		if ok {
			if raw, err = c.send(ctx, method, path, body, params, nil); err != nil {
				return nil, err
			}
		}
	}
	return unwrap(raw)
}

// Request is Do with a background context (v1 signature).
func (c *HTTPClient) Request(method, path string, body interface{}, params map[string]string) (map[string]interface{}, error) {
	return c.Do(context.Background(), method, path, body, params)
}

// Get sends GET with optional query parameters.
func (c *HTTPClient) Get(path string, params map[string]string) (map[string]interface{}, error) {
	return c.Request(http.MethodGet, path, nil, params)
}

// Post sends POST with a JSON body.
func (c *HTTPClient) Post(path string, body interface{}) (map[string]interface{}, error) {
	return c.Request(http.MethodPost, path, body, nil)
}

// Put sends PUT with a JSON body.
func (c *HTTPClient) Put(path string, body interface{}) (map[string]interface{}, error) {
	return c.Request(http.MethodPut, path, body, nil)
}

// Delete sends DELETE.
func (c *HTTPClient) Delete(path string) (map[string]interface{}, error) {
	return c.Request(http.MethodDelete, path, nil, nil)
}
