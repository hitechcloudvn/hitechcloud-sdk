module HiTechCloud
  module Resources
    class NetworkServices < Base

        # Get IPs
        def ips(id)
          @http.get("/service/%{id}/ip" % { id: id })
        end

        # Get rDNS
        def rdns(id)
          @http.get("/service/%{id}/rdns" % { id: id })
        end

        # Set rDNS
        def set_rdns(id, data)
          @http.post("/service/%{id}/rdns" % { id: id }, data)
      end
    end
  end
end
