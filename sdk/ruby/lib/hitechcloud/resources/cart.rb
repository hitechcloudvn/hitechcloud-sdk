module HiTechCloud
  module Resources
    class Cart < Base

        # List categories
        def categories
          @http.get("/category")
        end

        # List products
        def products(category_id)
          @http.get("/category/%{category_id}/product" % { category_id: category_id })
        end

        # Get order info
        def order_info(product_id)
          @http.get("/order/%{product_id}" % { product_id: product_id })
        end

        # Create order
        def create_order(product_id, data)
          @http.post("/order/%{product_id}" % { product_id: product_id }, data)
        end

        # Checkout
        def checkout(data)
          @http.post("/order", data)
        end

        # Get quote
        def quote(data)
          @http.post("/quote", data)
      end
    end
  end
end
