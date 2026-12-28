module HiTechCloud
  module Resources
    class BareMetal < Base

        # Get reinstall templates
        def reinstall_templates(id)
          @http.get("/service/%{id}/reinstall/templates" % { id: id })
        end

        # Cancel diagnostics
        def cancel_diag(id)
          @http.post("/service/%{id}/diag/cancel" % { id: id })
        end

        # Get diag templates
        def diag_templates(id)
          @http.get("/service/%{id}/diag/templates" % { id: id })
        end

        # Get diagnostics
        def diag(id)
          @http.get("/service/%{id}/diag" % { id: id })
        end

        # Run diagnostics
        def run_diag(id, data)
          @http.post("/service/%{id}/diag" % { id: id }, data)
        end

        # Get rescue templates
        def rescue_templates(id)
          @http.get("/service/%{id}/rescue/templates" % { id: id })
        end

        # Get rescue mode
        def rescue(id)
          @http.get("/service/%{id}/rescue" % { id: id })
        end

        # Enter rescue mode
        def enter_rescue(id, data)
          @http.post("/service/%{id}/rescue" % { id: id }, data)
        end

        # Cancel rescue mode
        def cancel_rescue(id)
          @http.post("/service/%{id}/rescue/cancel" % { id: id })
        end

        # Get server info
        def info(id)
          @http.get("/service/%{id}/info" % { id: id })
        end

        # Set hostname
        def set_hostname(id, data)
          @http.post("/service/%{id}/hostname" % { id: id }, data)
        end

        # Get IPs
        def ips(id)
          @http.get("/service/%{id}/ips" % { id: id })
        end

        # Add IP
        def add_ip(id, data)
          @http.post("/service/%{id}/ips" % { id: id }, data)
        end

        # Get VLANs
        def vlans(id)
          @http.get("/service/%{id}/vlans" % { id: id })
        end

        # Get IP
        def ip(id, ip)
          @http.get("/service/%{id}/ips/%{ip}" % { id: id, ip: ip })
        end

        # Update IP (POST /service/{id}/ips/{ip})
        def update_ip(id, ip, data)
          @http.post("/service/%{id}/ips/%{ip}" % { id: id, ip: ip }, data)
        end

        # Get reinstall info
        def reinstall(id)
          @http.get("/service/%{id}/reinstall" % { id: id })
        end

        # Reinstall
        def do_reinstall(id, data)
          @http.post("/service/%{id}/reinstall" % { id: id }, data)
        end

        # Get status
        def status(id)
          @http.get("/service/%{id}/status" % { id: id })
        end

        POWER_ROUTES = {
          'poweron' => 'poweron', 'on' => 'poweron', 'start' => 'poweron',
          'poweroff' => 'poweroff', 'off' => 'poweroff', 'stop' => 'poweroff', 'shutdown' => 'poweroff',
          'reboot' => 'reboot', 'restart' => 'reboot', 'reset' => 'reboot'
        }.freeze

        # Power action: POST /service/{id}/poweron|poweroff|reboot. action is poweron, poweroff or reboot
        # (also on/start, off/stop/shutdown, restart/reset); anything else raises ArgumentError.
        def power(id, action, data = nil)
          route = POWER_ROUTES[action.to_s.downcase]
          raise ArgumentError, "unsupported power action #{action.inspect}: use poweron, poweroff or reboot" unless route

          @http.post("/service/%{id}/%{route}" % { id: id, route: route }, data)
        end

        # Get server stock
        def server_stock
          @http.get("/serverstock")
      end
    end
  end
end
