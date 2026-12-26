package hitechcloud

import "context"

// AuthResource calls Account Authentication endpoints directly.
// Prefer HiTechCloud.Login / Logout, which also store or clear tokens.
type AuthResource struct {
	client *HTTPClient
}

// Login - POST /login (stores the returned token pair).
func (r *AuthResource) Login(username string, password string) (map[string]interface{}, error) {
	return r.client.login(context.Background(), username, password, "", nil)
}

// Logout - POST /logout.
func (r *AuthResource) Logout() (map[string]interface{}, error) {
	return r.client.Post("/logout", nil)
}

// RefreshToken - POST /token using the stored refresh token.
func (r *AuthResource) RefreshToken() (map[string]interface{}, error) {
	return r.client.refresh(context.Background())
}

// RevokeToken - POST /revoke.
func (r *AuthResource) RevokeToken() (map[string]interface{}, error) {
	return r.client.Post("/revoke", nil)
}

// PasswordReset - POST /passwordreset.
func (r *AuthResource) PasswordReset(email string) (map[string]interface{}, error) {
	raw, err := r.client.send(context.Background(), "POST", "/passwordreset", map[string]string{"email": email}, nil, &noToken)
	if err != nil {
		return nil, err
	}
	return unwrap(raw)
}

// Signup - POST /signup.
func (r *AuthResource) Signup(email string, password string, firstName string, lastName string) (map[string]interface{}, error) {
	body := map[string]string{"email": email, "password": password, "first_name": firstName, "last_name": lastName}
	raw, err := r.client.send(context.Background(), "POST", "/signup", body, nil, &noToken)
	if err != nil {
		return nil, err
	}
	return unwrap(raw)
}
