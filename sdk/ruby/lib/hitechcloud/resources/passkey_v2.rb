module HiTechCloud
  module Resources
    class PasskeyV2 < Base

        # Get status
        # @deprecated Not available in the HiTechCloud User API (GET passkeyv2/status/{user_type}/{user_id} is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def status(_user_type, _user_id)
          not_available('PasskeyV2#status', 'GET passkeyv2/status/{user_type}/{user_id}', 'use the client area')
        end

        # List credentials
        # @deprecated Not available in the HiTechCloud User API (GET passkeyv2/credentials/{user_type}/{user_id} is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def credentials(_user_type, _user_id)
          not_available('PasskeyV2#credentials', 'GET passkeyv2/credentials/{user_type}/{user_id}', 'use the client area')
        end

        # Delete credential
        # @deprecated Not available in the HiTechCloud User API (POST passkeyv2/credentials/{user_type}/{user_id}/delete is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def delete_credential(_user_type, _user_id, _data)
          not_available('PasskeyV2#delete_credential', 'POST passkeyv2/credentials/{user_type}/{user_id}/delete', 'use the client area')
        end

        # Send email OTP
        # @deprecated Not available in the HiTechCloud User API (POST passkeyv2/email_otp/send is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def send_email_otp(_data)
          not_available('PasskeyV2#send_email_otp', 'POST passkeyv2/email_otp/send', 'use the client area')
        end

        # Verify email OTP
        # @deprecated Not available in the HiTechCloud User API (POST passkeyv2/email_otp/verify is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def verify_email_otp(_data)
          not_available('PasskeyV2#verify_email_otp', 'POST passkeyv2/email_otp/verify', 'use the client area')
        end

        # Disable MFA
        # @deprecated Not available in the HiTechCloud User API (POST passkeyv2/disable/{user_type}/{user_id} is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def disable_mfa(_user_type, _user_id)
          not_available('PasskeyV2#disable_mfa', 'POST passkeyv2/disable/{user_type}/{user_id}', 'use the client area')
        end
    end
  end
end
