module HiTechCloud
  module Resources
    class Affiliate < Base

        # Get affiliate summary
        def summary
          @http.get("/affiliates/summary")
        end

        # Get campaigns
        def campaigns
          @http.get("/affiliates/campaigns")
        end

        # Get commissions
        def commissions
          @http.get("/affiliates/commissions")
        end

        # Get payouts
        def payouts
          @http.get("/affiliates/payouts")
        end

        # Get vouchers
        def vouchers
          @http.get("/affiliates/vouchers")
        end

        # Get commission plans
        def commission_plans
          @http.get("/affiliates/commissionplans")
      end
    end
  end
end
