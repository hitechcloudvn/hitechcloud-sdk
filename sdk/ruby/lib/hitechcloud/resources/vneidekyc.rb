module HiTechCloud
  module Resources
    class Vneidekyc < Base

        # Create eKYC session
        # @deprecated Not available in the HiTechCloud User API (GET vneidekyc/ekyc/session is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def ekyc_session
          not_available('Vneidekyc#ekyc_session', 'GET vneidekyc/ekyc/session', 'use the client area')
        end

        # Get session
        # @deprecated Not available in the HiTechCloud User API (GET vneidekyc/ekyc/session/{session_hash} is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def get_session(_session_hash)
          not_available('Vneidekyc#get_session', 'GET vneidekyc/ekyc/session/{session_hash}', 'use the client area')
        end

        # List sessions
        # @deprecated Not available in the HiTechCloud User API (GET vneidekyc/ekyc/list/{client_id} is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def list_sessions(_client_id)
          not_available('Vneidekyc#list_sessions', 'GET vneidekyc/ekyc/list/{client_id}', 'use the client area')
        end

        # Upload document
        # @deprecated Not available in the HiTechCloud User API (POST vneidekyc/ekyc/{session_hash}/upload is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def upload(_session_hash, _data)
          not_available('Vneidekyc#upload', 'POST vneidekyc/ekyc/{session_hash}/upload', 'use the client area')
        end

        # Submit
        # @deprecated Not available in the HiTechCloud User API (POST vneidekyc/ekyc/{session_hash}/submit is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def submit(_session_hash)
          not_available('Vneidekyc#submit', 'POST vneidekyc/ekyc/{session_hash}/submit', 'use the client area')
        end

        # Cancel
        # @deprecated Not available in the HiTechCloud User API (POST vneidekyc/ekyc/{session_hash}/cancel is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def cancel(_session_hash)
          not_available('Vneidekyc#cancel', 'POST vneidekyc/ekyc/{session_hash}/cancel', 'use the client area')
        end

        # Accept
        # @deprecated Not available in the HiTechCloud User API (POST vneidekyc/ekyc/{session_hash}/accept is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def accept(_session_hash)
          not_available('Vneidekyc#accept', 'POST vneidekyc/ekyc/{session_hash}/accept', 'use the client area')
        end

        # Reject
        # @deprecated Not available in the HiTechCloud User API (POST vneidekyc/ekyc/{session_hash}/reject is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def reject(_session_hash)
          not_available('Vneidekyc#reject', 'POST vneidekyc/ekyc/{session_hash}/reject', 'use the client area')
        end

        # Org lookup
        # @deprecated Not available in the HiTechCloud User API (POST vneidekyc/org/lookup is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def org_lookup(_data)
          not_available('Vneidekyc#org_lookup', 'POST vneidekyc/org/lookup', 'use the client area')
        end

        # Start org verification
        # @deprecated Not available in the HiTechCloud User API (POST vneidekyc/org/start is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def org_start(_data)
          not_available('Vneidekyc#org_start', 'POST vneidekyc/org/start', 'use the client area')
        end

        # Get org session
        # @deprecated Not available in the HiTechCloud User API (GET vneidekyc/org/{org_hash} is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def org_session(_org_hash)
          not_available('Vneidekyc#org_session', 'GET vneidekyc/org/{org_hash}', 'use the client area')
        end

        # Accept org
        # @deprecated Not available in the HiTechCloud User API (POST vneidekyc/org/{org_hash}/accept is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def org_accept(_org_hash)
          not_available('Vneidekyc#org_accept', 'POST vneidekyc/org/{org_hash}/accept', 'use the client area')
        end

        # Reject org
        # @deprecated Not available in the HiTechCloud User API (POST vneidekyc/org/{org_hash}/reject is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def org_reject(_org_hash)
          not_available('Vneidekyc#org_reject', 'POST vneidekyc/org/{org_hash}/reject', 'use the client area')
        end

        # Upload PDF
        # @deprecated Not available in the HiTechCloud User API (POST vneidekyc/pdf/upload is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def pdf_upload(_data)
          not_available('Vneidekyc#pdf_upload', 'POST vneidekyc/pdf/upload', 'use the client area')
        end

        # Get PDF status
        # @deprecated Not available in the HiTechCloud User API (GET vneidekyc/pdf/{pdf_hash} is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def pdf_status(_pdf_hash)
          not_available('Vneidekyc#pdf_status', 'GET vneidekyc/pdf/{pdf_hash}', 'use the client area')
        end

        # Get client status
        # @deprecated Not available in the HiTechCloud User API (GET vneidekyc/client/{client_id}/status is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def client_status(_client_id)
          not_available('Vneidekyc#client_status', 'GET vneidekyc/client/{client_id}/status', 'use the client area')
        end
    end
  end
end
