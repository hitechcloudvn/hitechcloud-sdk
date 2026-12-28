# frozen_string_literal: true

module HiTechCloud
  module Resources
    class Base
      def initialize(http_client)
        @http = http_client
      end

      private

      # The method has no endpoint in the User API: raise without sending a request.
      def not_available(operation, endpoint, hint = nil)
        raise EndpointNotAvailableError.new(operation, endpoint, hint)
      end
    end
  end
end
