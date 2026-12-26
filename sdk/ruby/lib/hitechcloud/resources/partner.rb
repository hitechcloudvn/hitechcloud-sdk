module HiTechCloud
  module Resources
    class Partner < Base

        # Get partner info
        def info
          @http.get("/partner")
        end

        # Apply
        def apply(data)
          @http.post("/partner/apply", data)
        end

        # Get tiers
        def tiers
          @http.get("/partner/tiers")
        end

        # Get pricing
        def pricing
          @http.get("/partner/pricing")
        end

        # Get customers
        def customers
          @http.get("/partner/customers")
        end

        # Get earnings
        def earnings
          @http.get("/partner/earnings")
        end

        # Get wallet
        def wallet
          @http.get("/partner/wallet")
        end

        # Get payouts
        def payouts
          @http.get("/partner/payouts")
        end

        # Request payout
        def request_payout(data)
          @http.post("/partner/payouts", data)
        end

        # Get leads
        def leads
          @http.get("/partner/leads")
        end

        # Create lead
        def create_lead(data)
          @http.post("/partner/leads", data)
        end

        # Get referral
        def referral
          @http.get("/partner/referral")
        end

        # Get rates
        def rates
          @http.get("/partner/rates")
      end
    end
  end
end
