module HiTechCloud
  module Resources
    class DnsManage < Base

        # Register DNS
        def register_dns(id, data)
          @http.post("/domain/%{id}/reg" % { id: id }, data)
        end

        # Get DNS records
        def dns_records(id)
          @http.get("/domain/%{id}/dns" % { id: id })
        end

        # Create DNS record
        def create_dns_record(id, data)
          @http.post("/domain/%{id}/dns" % { id: id }, data)
        end

        # Update DNS record
        def update_dns_record(id, index, data)
          @http.put("/domain/%{id}/dns/%{index}" % { id: id, index: index }, data)
        end

        # Delete DNS record
        def delete_dns_record(id, index)
          @http.delete("/domain/%{id}/dns/%{index}" % { id: id, index: index })
        end

        # Get DNS types
        def dns_types(id)
          @http.get("/domain/%{id}/dns/types" % { id: id })
        end

        # Get DNSSEC flags
        def dnssec_flags(id)
          @http.get("/domain/%{id}/dnssec/flags" % { id: id })
        end

        # Get DNSSEC
        def dnssec(id)
          @http.get("/domain/%{id}/dnssec" % { id: id })
        end

        # Add a DNSSEC key (PUT /domain/{id}/dnssec)
        def create_dnssec(id, data)
          @http.put("/domain/%{id}/dnssec" % { id: id }, data)
        end

        # Remove a DNSSEC key (DELETE /domain/{id}/dnssec/{key}); key is the DNSSEC key id
        def delete_dnssec(id, key = nil)
          raise ArgumentError, 'DnsManage#delete_dnssec needs the DNSSEC key id' if key.nil? || key.to_s.empty?

          @http.delete("/domain/%{id}/dnssec/%{key}" % { id: id, key: key })
      end
    end
  end
end
