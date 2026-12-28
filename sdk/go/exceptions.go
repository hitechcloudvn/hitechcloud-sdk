package hitechcloud

import (
	"errors"
	"fmt"
	"strings"
)

// HiTechCloudError is the base error type. StatusCode is 0 when no response was received.
type HiTechCloudError struct {
	StatusCode int
	Message    string
	// Data is the decoded JSON body (nil when the body was not a JSON object).
	Data map[string]interface{}
	// Body is the raw response body.
	Body []byte
}

func (e *HiTechCloudError) Error() string {
	if e.StatusCode == 0 {
		return "hitechcloud: " + e.Message
	}
	return fmt.Sprintf("hitechcloud: HTTP %d: %s", e.StatusCode, e.Message)
}

// AuthenticationError represents 401 errors.
type AuthenticationError struct{ HiTechCloudError }

// AuthorizationError represents 403 errors.
type AuthorizationError struct{ HiTechCloudError }

// NotFoundError represents 404 errors.
type NotFoundError struct{ HiTechCloudError }

// ValidationError represents 400 and 422 errors.
type ValidationError struct{ HiTechCloudError }

// ServerError represents 5xx errors.
type ServerError struct{ HiTechCloudError }

// RateLimitError represents 429 errors. RetryAfter is in seconds (0 when unknown).
type RateLimitError struct {
	HiTechCloudError
	RetryAfter int
}

// NetworkError means no response was received (connection failure or timeout).
type NetworkError struct {
	HiTechCloudError
	Timeout bool
	Err     error
}

func (e *NetworkError) Unwrap() error { return e.Err }

// TwoFactorRequiredError means the server asked for a second factor and no code was supplied.
// Data holds the server challenge.
type TwoFactorRequiredError struct{ HiTechCloudError }

// StatusCodeOf returns the HTTP status of an SDK error, or 0.
func StatusCodeOf(err error) int {
	var base interface{ status() int }
	if errors.As(err, &base) {
		return base.status()
	}
	return 0
}

func (e *HiTechCloudError) status() int { return e.StatusCode }

func messageFrom(data map[string]interface{}, statusCode int) string {
	for _, key := range []string{"error", "message", "errors"} {
		switch v := data[key].(type) {
		case string:
			if v != "" {
				return v
			}
		case []interface{}:
			parts := make([]string, 0, len(v))
			for _, item := range v {
				parts = append(parts, fmt.Sprint(item))
			}
			if len(parts) > 0 {
				return strings.Join(parts, "; ")
			}
		}
	}
	return fmt.Sprintf("HTTP %d", statusCode)
}

func mapError(statusCode int, data map[string]interface{}, body []byte, retryAfter int) error {
	base := HiTechCloudError{StatusCode: statusCode, Message: messageFrom(data, statusCode), Data: data, Body: body}
	switch {
	case statusCode == 401:
		return &AuthenticationError{base}
	case statusCode == 403:
		return &AuthorizationError{base}
	case statusCode == 404:
		return &NotFoundError{base}
	case statusCode == 400 || statusCode == 422:
		return &ValidationError{base}
	case statusCode == 429:
		return &RateLimitError{HiTechCloudError: base, RetryAfter: retryAfter}
	case statusCode >= 500:
		return &ServerError{base}
	default:
		return &base
	}
}

// ErrEndpointNotAvailable is matched (errors.Is) by the error returned from SDK methods whose
// endpoint is not part of the HiTechCloud User API (openapi.json). No request is sent.
var ErrEndpointNotAvailable = errors.New("hitechcloud: endpoint not available in the User API")

// EndpointNotAvailableError is returned, without sending a request, by deprecated SDK methods whose
// endpoint is not part of the HiTechCloud User API. Operation is the SDK method, Endpoint the old
// request (e.g. "GET service/{id}/pbs").
type EndpointNotAvailableError struct {
	HiTechCloudError
	Operation string
	Endpoint  string
}

// Is reports whether target is ErrEndpointNotAvailable.
func (e *EndpointNotAvailableError) Is(target error) bool { return target == ErrEndpointNotAvailable }

func notAvailable(operation, endpoint, hint string) (map[string]interface{}, error) {
	msg := fmt.Sprintf("%s is not available in the HiTechCloud User API (%s)", operation, endpoint)
	if hint != "" {
		msg += "; " + hint
	}
	return nil, &EndpointNotAvailableError{HiTechCloudError{Message: msg}, operation, endpoint}
}

func invalidArgument(msg string) error {
	return &ValidationError{HiTechCloudError{Message: msg}}
}
