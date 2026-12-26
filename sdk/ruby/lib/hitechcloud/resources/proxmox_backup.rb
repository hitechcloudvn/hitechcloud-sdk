module HiTechCloud
  module Resources
    class ProxmoxBackup < Base

        # Get PBS info
        def pbs(id)
          @http.get("/service/%{id}/pbs" % { id: id })
        end

        # Get credentials
        def credentials(id)
          @http.get("/service/%{id}/pbs/credentials" % { id: id })
        end

        # Get usage
        def usage(id)
          @http.get("/service/%{id}/pbs/usage" % { id: id })
        end

        # Get metrics
        def metrics(id)
          @http.get("/service/%{id}/pbs/metrics" % { id: id })
        end

        # Get snapshots
        def snapshots(id)
          @http.get("/service/%{id}/pbs/snapshots" % { id: id })
        end

        # Get groups
        def groups(id)
          @http.get("/service/%{id}/pbs/groups" % { id: id })
        end

        # Change password
        def change_password(id, data)
          @http.post("/service/%{id}/pbs/password" % { id: id }, data)
        end

        # Create token
        def create_token(id, data)
          @http.post("/service/%{id}/pbs/token" % { id: id }, data)
        end

        # Delete token
        def delete_token(id)
          @http.delete("/service/%{id}/pbs/token" % { id: id })
      end
    end
  end
end
