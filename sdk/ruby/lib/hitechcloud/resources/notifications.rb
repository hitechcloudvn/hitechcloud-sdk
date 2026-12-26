module HiTechCloud
  module Resources
    class Notifications < Base

        # List notifications
        def notifications
          @http.get("/notifications")
        end

        # Get new notifications
        def new_notifications
          @http.get("/notifications/new")
        end

        # Acknowledge notification
        def acknowledge(id)
          @http.put("/notifications/%{id}/ack" % { id: id })
      end
    end
  end
end
