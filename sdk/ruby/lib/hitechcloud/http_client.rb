# frozen_string_literal: true

require 'net/http'
require 'json'
require 'uri'
require 'time'
require 'openssl'
require 'timeout'

module HiTechCloud
  # Authenticated transport shared by all resources: timeout, bounded retries
  # (429 for any method; 502/503/504 and network errors for GET/HEAD only),
  # lazy password login, a generic second-factor step and one refresh on 401.
  class HTTPClient
    RETRYABLE = [429, 502, 503, 504].freeze
    IDEMPOTENT = %w[GET HEAD OPTIONS].freeze
    TWO_FACTOR_KEY = /\A(mfa|2fa|tfa|twofa|two_?factor|otp|totp)(_?(required|enabled|needed|pending))?\z/i.freeze
    TWO_FACTOR_FLAG = /\A(requires?|need|needs)_?(mfa|2fa|tfa|two_?factor|otp|totp)\z/i.freeze
    TWO_FACTOR_TEXT = /(2fa|mfa|tfa|two[ _-]?factor|\botp\b|totp|authenticator|verification code)/i.freeze
    CHALLENGE_FIELDS = %w[mfa_token tfa_token challenge challenge_id login_token session session_id].freeze
    NETWORK_ERRORS = [IOError, SystemCallError, SocketError, Timeout::Error, OpenSSL::SSL::SSLError].freeze

    attr_accessor :token, :refresh_token, :username, :password, :two_factor_handler, :sleeper
    attr_reader :base_url

    def initialize(base_url, timeout: 30, max_retries: 3, max_retry_delay: 30)
      @base_url = base_url.dup
      @base_url = @base_url.delete_suffix('/') while @base_url.end_with?('/')
      @timeout = timeout
      @max_retries = max_retries
      @max_retry_delay = max_retry_delay
      @token = nil
      @sleeper = ->(seconds) { sleep(seconds) }
    end

    def self.parse_retry_after(value)
      return nil if value.nil? || value.strip.empty?

      Float(value.strip)
    rescue ArgumentError
      begin
        [Time.httpdate(value.strip) - Time.now, 0].max
      rescue ArgumentError
        nil
      end
    end

    def backoff(attempt)
      exp = [@max_retry_delay, 0.5 * (2**attempt)].min
      (exp / 2.0) + (rand * exp / 2.0)
    end

    # One logical request with retries. Returns [status, data, headers]; never raises for HTTP status.
    def send_request(method, path, body: nil, params: nil, auth: true)
      method = method.to_s.upcase
      url = "#{@base_url}#{path.start_with?('/') ? path : "/#{path}"}"
      query = (params || {}).reject { |_, v| v.nil? }
      url += "?#{URI.encode_www_form(query)}" unless query.empty?
      uri = URI(url)
      idempotent = IDEMPOTENT.include?(method)
      attempt = 0
      loop do
        begin
          response = perform(uri, method, body, auth ? @token : nil)
        rescue *NETWORK_ERRORS => e
          if idempotent && attempt < @max_retries
            @sleeper.call(backoff(attempt))
            attempt += 1
            next
          end
          raise NetworkError.new("Network error: #{method} #{path}: #{e.message}", status_code: 0)
        end
        status = response.code.to_i
        if RETRYABLE.include?(status) && attempt < @max_retries && (status == 429 || idempotent)
          delay = self.class.parse_retry_after(response['Retry-After']) || backoff(attempt)
          if delay <= @max_retry_delay
            @sleeper.call(delay)
            attempt += 1
            next
          end
        end
        return [status, decode(response.body), response]
      end
    end

    def unwrap(status, data, response)
      if status >= 400
        retry_after = self.class.parse_retry_after(response['Retry-After'])
        reset = self.class.parse_retry_after(response['X-RateLimit-Reset'])
        retry_after ||= reset if reset && reset <= 86_400
        HiTechCloud.map_error(status, data, retry_after: retry_after&.ceil)
      end
      data
    end

    def self.two_factor_challenge?(data)
      return false unless data.is_a?(Hash)
      return false if data['token'].is_a?(String) && !data['token'].empty?

      flagged = data.any? do |key, value|
        (key.to_s.match?(TWO_FACTOR_KEY) || key.to_s.match?(TWO_FACTOR_FLAG)) && ![false, nil, 0].include?(value)
      end
      return true if flagged

      %w[error message errors].any? do |key|
        Array(data[key]).any? { |m| m.is_a?(String) && m.match?(TWO_FACTOR_TEXT) }
      end
    end

    # POST /login; handles a second-factor step when the server asks for one, then stores the token pair.
    def login(username, password, code: nil)
      @username = username
      @password = password
      creds = { 'username' => username, 'password' => password }
      status, data, response = send_request('POST', '/login', body: creds, auth: false)
      if self.class.two_factor_challenge?(data)
        code ||= @two_factor_handler&.call(data)
        if code.nil? || code.to_s.empty?
          raise TwoFactorRequiredError.new('Two-factor authentication required', status_code: status, data: data)
        end

        second = creds.merge('code' => code, 'mfa' => code)
        CHALLENGE_FIELDS.each { |f| second[f] = data[f] if data.key?(f) }
        status, data, response = send_request('POST', '/login', body: second, auth: false)
      end
      store(unwrap(status, data, response))
    end

    # POST /token with the stored refresh token.
    def refresh
      raise AuthenticationError.new('No refresh token available', status_code: 401) unless @refresh_token

      rt = @refresh_token
      store(unwrap(*send_request('POST', '/token', body: { 'refresh_token' => rt }, params: { 'refresh_token' => rt }, auth: false)))
    end

    def anonymous(method, path, body: nil)
      unwrap(*send_request(method, path, body: body, auth: false))
    end

    # Authenticated request: lazy login, one refresh + retry on 401. Path has no /api prefix.
    def request(method, path, body: nil, params: nil)
      login(@username, @password) if @token.nil? && @username && @password
      used = @token
      status, data, response = send_request(method, path, body: body, params: params)
      if status == 401 && recover(used)
        status, data, response = send_request(method, path, body: body, params: params)
      end
      unwrap(status, data, response)
    end

    def get(path, params = nil, **opts)
      request('GET', path, params: opts.fetch(:params, params))
    end

    def post(path, data = nil, **opts)
      request('POST', path, body: opts.fetch(:body, data))
    end

    def put(path, data = nil, **opts)
      request('PUT', path, body: opts.fetch(:body, data))
    end

    def delete(path, data = nil, **opts)
      request('DELETE', path, body: opts.fetch(:body, data))
    end

    private

    def perform(uri, method, body, bearer)
      http = Net::HTTP.new(uri.host, uri.port)
      http.use_ssl = uri.scheme == 'https'
      http.open_timeout = @timeout
      http.read_timeout = @timeout
      klass = { 'GET' => Net::HTTP::Get, 'POST' => Net::HTTP::Post, 'PUT' => Net::HTTP::Put,
                'DELETE' => Net::HTTP::Delete, 'PATCH' => Net::HTTP::Patch, 'HEAD' => Net::HTTP::Head }.fetch(method)
      req = klass.new(uri)
      req['Accept'] = 'application/json'
      req['User-Agent'] = USER_AGENT
      req['Authorization'] = "Bearer #{bearer}" if bearer && !bearer.empty?
      unless body.nil?
        req['Content-Type'] = 'application/json'
        req.body = body.to_json
      end
      http.request(req)
    end

    def decode(text)
      return {} if text.nil? || text.strip.empty?

      parsed = JSON.parse(text)
      parsed.is_a?(Hash) ? parsed : { 'data' => parsed }
    rescue JSON::ParserError
      { 'data' => text }
    end

    def store(result)
      token = result['token']
      unless token.is_a?(String) && !token.empty?
        raise AuthenticationError.new('Response did not contain a token', status_code: 200, data: result)
      end

      refresh = result['refresh'] || result['refresh_token']
      @token = token
      @refresh_token = refresh.is_a?(String) && !refresh.empty? ? refresh : nil
      result
    end

    def recover(failed)
      return false if failed&.start_with?('hbuat_')

      if @refresh_token
        refresh
      elsif @username && @password
        login(@username, @password)
      else
        return false
      end
      true
    rescue TwoFactorRequiredError
      raise
    rescue HiTechCloudError
      false
    end
  end
end
