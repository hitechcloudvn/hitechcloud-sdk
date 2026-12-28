module HiTechCloud
  module Resources
    class Hosting < Base

        # Get reinstall info
        def reinstall(id)
          @http.get("/service/%{id}/reinstall" % { id: id })
        end

        # Reinstall
        def do_reinstall(id, data)
          @http.post("/service/%{id}/reinstall" % { id: id }, data)
        end

        # Get status
        def status(id)
          @http.get("/service/%{id}/status" % { id: id })
        end

        # Get bandwidth graphs (GET /service/{id}/bandwidth, same data as #bandwidth)
        def bandwidth_graphs(id)
          @http.get("/service/%{id}/bandwidth" % { id: id })
        end

        # Get bandwidth
        def bandwidth(id)
          @http.get("/service/%{id}/bandwidth" % { id: id })
        end

        # Reset password
        def reset_password(id, data)
          @http.post("/service/%{id}/reset" % { id: id }, data)
      end
    end
  end
end
