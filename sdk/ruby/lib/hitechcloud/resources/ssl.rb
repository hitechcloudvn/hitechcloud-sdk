module HiTechCloud
  module Resources
    class Ssl < Base

        # List certificates
        def certificates
          @http.get("/certificate")
        end

        # Get certificate
        def certificate(id)
          @http.get("/certificate/%{id}" % { id: id })
        end

        # Get certificate CRT
        def certificate_crt(id)
          @http.get("/certificate/%{id}/crt" % { id: id })
        end

        # List SSL orders
        def orders
          @http.get("/certificate/order")
        end

        # Create SSL order
        def create_order(data)
          @http.post("/certificate/order", data)
        end

        # Get order software
        def order_software(product_id)
          @http.get("/certificate/order/%{product_id}/software" % { product_id: product_id })
      end
    end
  end
end
