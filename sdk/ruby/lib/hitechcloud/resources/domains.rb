module HiTechCloud
  module Resources
    class Domains < Base

        # WHOIS lookup
        def whois(domain)
          @http.get("/whois/%{domain}" % { domain: domain })
        end

        # List domains
        def domains
          @http.get("/domain")
        end

        # Get domain
        def domain(id)
          @http.get("/domain/%{id}" % { id: id })
        end

        # Get domain by name
        def domain_by_name(name)
          @http.get("/domain/name/%{name}" % { name: name })
        end

        # Get nameservers
        def nameservers(id)
          @http.get("/domain/%{id}/ns" % { id: id })
        end

        # Update nameservers
        def update_nameservers(id, data)
          @http.put("/domain/%{id}/ns" % { id: id }, data)
        end

        # Get EPP code
        def epp_code(id)
          @http.get("/domain/%{id}/epp" % { id: id })
        end

        # Sync domain (POST /domain/{id}/sync)
        def sync_domain(id)
          @http.post("/domain/%{id}/sync" % { id: id })
        end

        # Get reglock
        def reglock(id)
          @http.get("/domain/%{id}/reglock" % { id: id })
        end

        # Update reglock
        def update_reglock(id, data)
          @http.put("/domain/%{id}/reglock" % { id: id }, data)
        end

        # Update ID protection
        def id_protection(id, data)
          @http.put("/domain/%{id}/idprotection" % { id: id }, data)
        end

        # Get domain contacts
        def domain_contacts(id)
          @http.get("/domain/%{id}/contact" % { id: id })
        end

        # Update domain contacts
        def update_contacts(id, data)
          @http.put("/domain/%{id}/contact" % { id: id }, data)
        end

        # Get email forwarding
        def email_forwarding(id)
          @http.get("/domain/%{id}/emforwarding" % { id: id })
        end

        # Update email forwarding
        def update_email_forwarding(id, data)
          @http.put("/domain/%{id}/emforwarding" % { id: id }, data)
        end

        # Check availability (POST /domain/lookup with name=domain)
        def availability(domain)
          @http.post("/domain/lookup", { 'name' => domain.to_s })
        end

        # List domain orders
        def orders
          @http.get("/domain/order")
        end

        # Create domain order
        def create_order(data)
          @http.post("/domain/order", data)
        end

        # Get order form
        def order_form(id)
          @http.get("/domain/order/%{id}/form" % { id: id })
        end

        # Renew domain
        def renew_domain(id, data)
          @http.post("/domain/%{id}/renew" % { id: id }, data)
        end

        # WHOIS lookup v2
        def whois_lookup(domain)
          @http.get("/whoislookup/%{domain}" % { domain: domain })
        end

        # Get domain documents
        def documents(id)
          @http.get("/domain/%{id}/documents" % { id: id })
      end
    end
  end
end
