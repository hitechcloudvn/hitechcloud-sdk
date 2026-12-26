module HiTechCloud
  module Resources
    class Contacts < Base

        # List contacts
        def contacts
          @http.get("/contact")
        end

        # Create contact
        def create_contact(data)
          @http.post("/contact", data)
        end

        # Get privileges
        def privileges
          @http.get("/contact/privileges")
        end

        # Get contact
        def contact(id)
          @http.get("/contact/%{id}" % { id: id })
        end

        # Update contact
        def update_contact(id, data)
          @http.put("/contact/%{id}" % { id: id }, data)
      end
    end
  end
end
