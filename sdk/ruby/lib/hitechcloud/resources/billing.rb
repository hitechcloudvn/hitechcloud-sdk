module HiTechCloud
  module Resources
    class Billing < Base

        # Get balance
        def balance
          @http.get("/balance")
        end

        # List invoices
        def invoices
          @http.get("/invoice")
        end

        # Get invoice
        def invoice(id)
          @http.get("/invoice/%{id}" % { id: id })
        end

        # Credit invoice
        def invoice_credit(id, data)
          @http.post("/invoice/%{id}/credit" % { id: id }, data)
        end

        # List payments
        def payments
          @http.get("/payment")
        end

        # Get payment fees
        def payment_fees
          @http.get("/payment/fees")
      end
    end
  end
end
