module HiTechCloud
  module Resources
    class CloudService < Base

        # Shutdown VM
        def shutdown(id, vmid)
          @http.post("/service/%{id}/vms/%{vmid}/shutdown" % { id: id, vmid: vmid })
        end

        # Reset VM
        def reset(id, vmid)
          @http.post("/service/%{id}/vms/%{vmid}/reset" % { id: id, vmid: vmid })
        end

        # Set hostname
        # @deprecated Not available in the HiTechCloud User API (POST service/{id}/vms/{vmid}/hostname is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def set_hostname(_id, _vmid, _data)
          not_available('CloudService#set_hostname', 'POST service/{id}/vms/{vmid}/hostname', 'use BareMetal#set_hostname (service/{id}/hostname)')
        end

        # Get IP pool
        def ip_pool(id, vmid)
          @http.get("/service/%{id}/vms/%{vmid}/ippool" % { id: id, vmid: vmid })
        end

        # Assign IP
        def assign_ip(id, vmid, pool)
          @http.post("/service/%{id}/vms/%{vmid}/ippool/%{pool}" % { id: id, vmid: vmid, pool: pool })
        end

        # List networks
        def networks(id)
          @http.get("/service/%{id}/networks" % { id: id })
        end

        # Create interface
        def create_interface(id, vmid, data)
          @http.post("/service/%{id}/vms/%{vmid}/interfaces" % { id: id, vmid: vmid }, data)
        end

        # Get interface
        def get_interface(id, vmid, iface)
          @http.get("/service/%{id}/vms/%{vmid}/interfaces/%{iface}" % { id: id, vmid: vmid, iface: iface })
        end

        # Update interface
        def update_interface(id, vmid, iface, data)
          @http.put("/service/%{id}/vms/%{vmid}/interfaces/%{iface}" % { id: id, vmid: vmid, iface: iface }, data)
        end

        # Delete interface
        def delete_interface(id, vmid, iface)
          @http.delete("/service/%{id}/vms/%{vmid}/interfaces/%{iface}" % { id: id, vmid: vmid, iface: iface })
      end
    end
  end
end
