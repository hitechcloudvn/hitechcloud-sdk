module HiTechCloud
  module Resources
    class ProxmoxBackup < Base

        # Get PBS info
        # @deprecated Not available in the HiTechCloud User API (GET service/{id}/pbs is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def pbs(_id)
          not_available('ProxmoxBackup#pbs', 'GET service/{id}/pbs', 'use the client area')
        end

        # Get credentials
        # @deprecated Not available in the HiTechCloud User API (GET service/{id}/pbs/credentials is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def credentials(_id)
          not_available('ProxmoxBackup#credentials', 'GET service/{id}/pbs/credentials', 'use the client area')
        end

        # Get usage
        # @deprecated Not available in the HiTechCloud User API (GET service/{id}/pbs/usage is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def usage(_id)
          not_available('ProxmoxBackup#usage', 'GET service/{id}/pbs/usage', 'use the client area')
        end

        # Get metrics
        # @deprecated Not available in the HiTechCloud User API (GET service/{id}/pbs/metrics is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def metrics(_id)
          not_available('ProxmoxBackup#metrics', 'GET service/{id}/pbs/metrics', 'use the client area')
        end

        # Get snapshots
        # @deprecated Not available in the HiTechCloud User API (GET service/{id}/pbs/snapshots is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def snapshots(_id)
          not_available('ProxmoxBackup#snapshots', 'GET service/{id}/pbs/snapshots', 'use the client area')
        end

        # Get groups
        # @deprecated Not available in the HiTechCloud User API (GET service/{id}/pbs/groups is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def groups(_id)
          not_available('ProxmoxBackup#groups', 'GET service/{id}/pbs/groups', 'use the client area')
        end

        # Change password
        # @deprecated Not available in the HiTechCloud User API (POST service/{id}/pbs/password is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def change_password(_id, _data)
          not_available('ProxmoxBackup#change_password', 'POST service/{id}/pbs/password', 'use the client area')
        end

        # Create token
        # @deprecated Not available in the HiTechCloud User API (POST service/{id}/pbs/token is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def create_token(_id, _data)
          not_available('ProxmoxBackup#create_token', 'POST service/{id}/pbs/token', 'use the client area')
        end

        # Delete token
        # @deprecated Not available in the HiTechCloud User API (DELETE service/{id}/pbs/token is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def delete_token(_id)
          not_available('ProxmoxBackup#delete_token', 'DELETE service/{id}/pbs/token', 'use the client area')
        end
    end
  end
end
