module HiTechCloud
  module Resources
    class EmailMfaV2 < Base

        # Get status
        # @deprecated Not available in the HiTechCloud User API (GET email_mfa_v2/status/{user_type}/{user_id} is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def status(_user_type, _user_id)
          not_available('EmailMfaV2#status', 'GET email_mfa_v2/status/{user_type}/{user_id}', 'use the client area')
        end

        # Send OTP
        # @deprecated Not available in the HiTechCloud User API (POST email_mfa_v2/send is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def send(_data)
          not_available('EmailMfaV2#send', 'POST email_mfa_v2/send', 'use the client area')
        end

        # Verify OTP
        # @deprecated Not available in the HiTechCloud User API (POST email_mfa_v2/verify is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def verify(_data)
          not_available('EmailMfaV2#verify', 'POST email_mfa_v2/verify', 'use the client area')
        end

        # List sessions
        # @deprecated Not available in the HiTechCloud User API (GET email_mfa_v2/list/{user_type}/{user_id} is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def list(_user_type, _user_id)
          not_available('EmailMfaV2#list', 'GET email_mfa_v2/list/{user_type}/{user_id}', 'use the client area')
        end

        # Revoke all
        # @deprecated Not available in the HiTechCloud User API (POST email_mfa_v2/revokeall is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def revoke_all(_data)
          not_available('EmailMfaV2#revoke_all', 'POST email_mfa_v2/revokeall', 'use the client area')
        end

        # Disable MFA
        # @deprecated Not available in the HiTechCloud User API (POST email_mfa_v2/disable is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def disable(_data)
          not_available('EmailMfaV2#disable', 'POST email_mfa_v2/disable', 'use the client area')
        end
    end
  end
end
