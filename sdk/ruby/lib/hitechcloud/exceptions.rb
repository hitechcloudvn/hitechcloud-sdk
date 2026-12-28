# frozen_string_literal: true

module HiTechCloud
  # Base error. status_code is 0 when no response was received; data is the decoded body.
  class HiTechCloudError < StandardError
    attr_reader :status_code, :data

    def initialize(message, status_code: nil, data: nil)
      super(message)
      @status_code = status_code || 0
      @data = data
    end

    alias status status_code
    alias body data
  end

  Error = HiTechCloudError

  class AuthenticationError < HiTechCloudError; end
  class TwoFactorRequiredError < AuthenticationError; end
  class AuthorizationError < HiTechCloudError; end
  class NotFoundError < HiTechCloudError; end
  class ValidationError < HiTechCloudError; end
  class ServerError < HiTechCloudError; end
  class NetworkError < HiTechCloudError; end

  # The SDK method has no endpoint in the HiTechCloud User API (not in openapi.json); no request was sent.
  class EndpointNotAvailableError < HiTechCloudError
    attr_reader :operation, :endpoint

    def initialize(operation, endpoint, hint = nil)
      message = "#{operation} is not available in the HiTechCloud User API (#{endpoint})"
      message += "; #{hint}" if hint && !hint.empty?
      super(message)
      @operation = operation
      @endpoint = endpoint
    end
  end

  class RateLimitError < HiTechCloudError
    # Seconds to wait, or nil when unknown.
    attr_reader :retry_after

    def initialize(message, retry_after: nil, **opts)
      super(message, **opts)
      @retry_after = retry_after
    end
  end

  def self.error_message(data, status_code)
    if data.is_a?(Hash)
      %w[error message errors].each do |key|
        value = data[key]
        return value if value.is_a?(String) && !value.empty?
        return value.map(&:to_s).join('; ') if value.is_a?(Array) && !value.empty?
      end
    end
    "HTTP #{status_code}"
  end

  def self.map_error(status_code, data, retry_after: nil)
    message = error_message(data, status_code)
    opts = { status_code: status_code, data: data }
    error =
      case status_code
      when 401 then AuthenticationError.new(message, **opts)
      when 403 then AuthorizationError.new(message, **opts)
      when 404 then NotFoundError.new(message, **opts)
      when 400, 422 then ValidationError.new(message, **opts)
      when 429 then RateLimitError.new(message, retry_after: retry_after, **opts)
      else status_code >= 500 ? ServerError.new(message, **opts) : HiTechCloudError.new(message, **opts)
      end
    raise error
  end
end
