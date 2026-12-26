module HiTechCloud
  module Resources
    class WillExpired < Base

        # List expiring items
        def list
          @http.get("/willexpired")
        end

        # Get summary
        def summary
          @http.get("/willexpired/summary")
        end

        # Get config
        def config
          @http.get("/willexpired/config")
        end

        # Get invoices
        def invoices
          @http.get("/willexpired/invoices")
        end

        # Get requests
        def requests
          @http.get("/willexpired/requests")
        end

        # Export
        def export
          @http.get("/willexpired/export")
        end

        # Get item
        def item(type, id)
          @http.get("/willexpired/%{type}/%{id}" % { type: type, id: id })
        end

        # Renew
        def renew(type, id, data)
          @http.post("/willexpired/%{type}/%{id}/renew" % { type: type, id: id }, data)
        end

        # Get autorenew
        def autorenew(type, id)
          @http.get("/willexpired/%{type}/%{id}/autorenew" % { type: type, id: id })
        end

        # Set autorenew
        def set_autorenew(type, id, data)
          @http.put("/willexpired/%{type}/%{id}/autorenew" % { type: type, id: id }, data)
      end
    end
  end
end
