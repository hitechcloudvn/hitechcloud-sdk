module HiTechCloud
  module Resources
    class Users < Base

        # Get user details
        def details
          @http.get("/details")
        end

        # Update user details
        def update_details(data)
          @http.put("/details", data)
        end

        # Get user logs
        def logs
          @http.get("/logs")
      end
    end
  end
end
