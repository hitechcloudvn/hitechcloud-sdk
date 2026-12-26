package hitechcloud

import (
	"context"
	"errors"
	"regexp"
	"strings"
)

// TwoFactorHandler returns a second-factor code for the given server challenge.
type TwoFactorHandler func(challenge map[string]interface{}) (string, error)

var (
	twoFactorKey  = regexp.MustCompile(`(?i)^(mfa|2fa|tfa|twofa|two_?factor|otp|totp)(_?(required|enabled|needed|pending))?$`)
	twoFactorFlag = regexp.MustCompile(`(?i)^(requires?|need|needs)_?(mfa|2fa|tfa|two_?factor|otp|totp)$`)
	twoFactorText = regexp.MustCompile(`(?i)(2fa|mfa|tfa|two[ _-]?factor|\botp\b|totp|authenticator|verification code)`)
	challengeKeys = []string{"mfa_token", "tfa_token", "challenge", "challenge_id", "login_token", "session", "session_id"}
	noToken       = ""
)

// isTwoFactorChallenge reports whether a login response asks for a second factor,
// based on typical flags or messages in the server response.
func isTwoFactorChallenge(data map[string]interface{}) bool {
	if t, ok := data["token"].(string); ok && t != "" {
		return false
	}
	for k, v := range data {
		if twoFactorKey.MatchString(k) || twoFactorFlag.MatchString(k) {
			switch x := v.(type) {
			case nil:
			case bool:
				if x {
					return true
				}
			case float64:
				if x != 0 {
					return true
				}
			default:
				return true
			}
		}
	}
	for _, key := range []string{"error", "message", "errors"} {
		switch v := data[key].(type) {
		case string:
			if twoFactorText.MatchString(v) {
				return true
			}
		case []interface{}:
			for _, item := range v {
				if s, ok := item.(string); ok && twoFactorText.MatchString(s) {
					return true
				}
			}
		}
	}
	return false
}

func (c *HTTPClient) usesPersonalToken() bool {
	return strings.HasPrefix(c.currentToken(), "hbuat_")
}

func (c *HTTPClient) store(data map[string]interface{}) (map[string]interface{}, error) {
	token, _ := data["token"].(string)
	if token == "" {
		return nil, &AuthenticationError{HiTechCloudError{StatusCode: 200, Message: "response did not contain a token", Data: data}}
	}
	refresh, _ := data["refresh"].(string)
	if refresh == "" {
		refresh, _ = data["refresh_token"].(string)
	}
	c.mu.Lock()
	c.token, c.refreshToken = token, refresh
	c.mu.Unlock()
	return data, nil
}

// login performs POST /login, handling a second-factor step when the server asks for one.
func (c *HTTPClient) login(ctx context.Context, username, password, code string, handler TwoFactorHandler) (map[string]interface{}, error) {
	c.mu.Lock()
	c.username, c.password = username, password
	if handler == nil {
		handler = c.twoFactor
	}
	c.mu.Unlock()
	first, err := c.send(ctx, "POST", "/login", map[string]string{"username": username, "password": password}, nil, &noToken)
	if err != nil {
		return nil, err
	}
	raw := first
	if isTwoFactorChallenge(first.data) {
		if code == "" && handler != nil {
			if code, err = handler(first.data); err != nil {
				return nil, err
			}
		}
		if code == "" {
			return nil, &TwoFactorRequiredError{HiTechCloudError{
				StatusCode: first.status, Message: "two-factor authentication required", Data: first.data, Body: first.body,
			}}
		}
		body := map[string]interface{}{"username": username, "password": password, "code": code, "mfa": code}
		for _, k := range challengeKeys {
			if v, ok := first.data[k]; ok {
				body[k] = v
			}
		}
		if raw, err = c.send(ctx, "POST", "/login", body, nil, &noToken); err != nil {
			return nil, err
		}
	}
	data, err := unwrap(raw)
	if err != nil {
		return nil, err
	}
	return c.store(data)
}

// refresh exchanges the refresh token for a new pair (POST /token).
func (c *HTTPClient) refresh(ctx context.Context) (map[string]interface{}, error) {
	c.mu.Lock()
	rt := c.refreshToken
	c.mu.Unlock()
	if rt == "" {
		return nil, &AuthenticationError{HiTechCloudError{StatusCode: 401, Message: "no refresh token available"}}
	}
	raw, err := c.send(ctx, "POST", "/token", map[string]string{"refresh_token": rt}, map[string]string{"refresh_token": rt}, &noToken)
	if err != nil {
		return nil, err
	}
	data, err := unwrap(raw)
	if err != nil {
		return nil, err
	}
	return c.store(data)
}

func (c *HTTPClient) ensureToken(ctx context.Context) error {
	c.mu.Lock()
	need := c.token == "" && c.username != "" && c.password != ""
	u, p := c.username, c.password
	c.mu.Unlock()
	if !need {
		return nil
	}
	_, err := c.login(ctx, u, p, "", nil)
	return err
}

// recoverAuth tries once to get a new token after a 401.
func (c *HTTPClient) recoverAuth(ctx context.Context, failed string) (bool, error) {
	if c.usesPersonalToken() {
		return false, nil
	}
	c.mu.Lock()
	if c.token != "" && c.token != failed {
		c.mu.Unlock()
		return true, nil
	}
	rt, u, p := c.refreshToken, c.username, c.password
	c.mu.Unlock()
	var err error
	switch {
	case rt != "":
		_, err = c.refresh(ctx)
	case u != "" && p != "":
		_, err = c.login(ctx, u, p, "", nil)
	default:
		return false, nil
	}
	if err != nil {
		var tfa *TwoFactorRequiredError
		if errors.As(err, &tfa) {
			return false, err
		}
		var apiErr interface{ status() int }
		if errors.As(err, &apiErr) {
			return false, nil
		}
		return false, err
	}
	return true, nil
}
