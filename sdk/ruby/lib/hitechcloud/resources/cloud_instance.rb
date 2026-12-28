module HiTechCloud
  module Resources
    class CloudInstance < Base

        # List VMs
        def vms(id)
          @http.get("/service/%{id}/vms" % { id: id })
        end

        # Create VM
        def create_vm(id, data)
          @http.post("/service/%{id}/vms" % { id: id }, data)
        end

        # Get VM
        def vm(id, vmid)
          @http.get("/service/%{id}/vms/%{vmid}" % { id: id, vmid: vmid })
        end

        # Delete VM
        def delete_vm(id, vmid)
          @http.delete("/service/%{id}/vms/%{vmid}" % { id: id, vmid: vmid })
        end

        # Update VM
        def update_vm(id, vmid, data)
          @http.put("/service/%{id}/vms/%{vmid}" % { id: id, vmid: vmid }, data)
        end

        # Stop VM
        def stop_vm(id, vmid)
          @http.post("/service/%{id}/vms/%{vmid}/stop" % { id: id, vmid: vmid })
        end

        # Start VM
        def start_vm(id, vmid)
          @http.post("/service/%{id}/vms/%{vmid}/start" % { id: id, vmid: vmid })
        end

        # Reboot VM
        def reboot_vm(id, vmid)
          @http.post("/service/%{id}/vms/%{vmid}/reboot" % { id: id, vmid: vmid })
        end

        # Reset password
        def reset_password(id, vmid, data)
          @http.post("/service/%{id}/vms/%{vmid}/resetpwd" % { id: id, vmid: vmid }, data)
        end

        # Rebuild VM
        def rebuild_vm(id, vmid, data)
          @http.post("/service/%{id}/vms/%{vmid}/rebuild" % { id: id, vmid: vmid }, data)
        end

        # Get VM IPs
        def vm_ips(id, vmid)
          @http.get("/service/%{id}/vms/%{vmid}/ips" % { id: id, vmid: vmid })
        end

        # Add VM IP
        # @deprecated Not available in the HiTechCloud User API (POST service/{id}/vms/{vmid}/ips is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def add_vm_ip(_id, _vmid, _data)
          not_available('CloudInstance#add_vm_ip', 'POST service/{id}/vms/{vmid}/ips', 'IPs are listed with CloudInstance#vm_ips; add/remove them in the client area')
        end

        # Get VM interfaces
        def vm_interfaces(id, vmid)
          @http.get("/service/%{id}/vms/%{vmid}/interfaces" % { id: id, vmid: vmid })
        end

        # Get CPU usage
        def cpu_usage(id, vmid)
          @http.get("/service/%{id}/vms/%{vmid}/usage/cpu" % { id: id, vmid: vmid })
        end

        # Get network usage
        def net_usage(id, vmid)
          @http.get("/service/%{id}/vms/%{vmid}/usage/net" % { id: id, vmid: vmid })
        end

        # Get disk usage
        # @deprecated Not available in the HiTechCloud User API (GET service/{id}/vms/{vmid}/usage/disk is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def disk_usage(_id, _vmid)
          not_available('CloudInstance#disk_usage', 'GET service/{id}/vms/{vmid}/usage/disk')
        end

        # Get storage
        # @deprecated Not available in the HiTechCloud User API (GET service/{id}/vms/{vmid}/storage is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def storage(_id, _vmid)
          not_available('CloudInstance#storage', 'GET service/{id}/vms/{vmid}/storage')
        end

        # Update storage
        # @deprecated Not available in the HiTechCloud User API (PUT service/{id}/vms/{vmid}/storage/{diskid} is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def update_storage(_id, _vmid, _diskid, _data)
          not_available('CloudInstance#update_storage', 'PUT service/{id}/vms/{vmid}/storage/{diskid}')
        end

        # List images
        # @deprecated Not available in the HiTechCloud User API (GET service/{id}/images is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def images(_id)
          not_available('CloudInstance#images', 'GET service/{id}/images')
        end

        # Create image
        # @deprecated Not available in the HiTechCloud User API (POST service/{id}/images is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def create_image(_id, _data)
          not_available('CloudInstance#create_image', 'POST service/{id}/images')
        end

        # Get interface IPs (GET /service/{id}/vms/{vmid}/ips?iface=)
        def interface_ips(id, vmid, iface)
          @http.get("/service/%{id}/vms/%{vmid}/ips" % { id: id, vmid: vmid }, { 'iface' => iface })
        end

        # Delete VM IP
        # @deprecated Not available in the HiTechCloud User API (DELETE service/{id}/vms/{vmid}/ips/{ipid} is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def delete_vm_ip(_id, _vmid, _ipid)
          not_available('CloudInstance#delete_vm_ip', 'DELETE service/{id}/vms/{vmid}/ips/{ipid}', 'IPs are listed with CloudInstance#vm_ips; add/remove them in the client area')
        end

        # Get VM rDNS
        # @deprecated Not available in the HiTechCloud User API (GET service/{id}/vms/{vmid}/rdns is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def vm_rdns(_id, _vmid)
          not_available('CloudInstance#vm_rdns', 'GET service/{id}/vms/{vmid}/rdns', 'use NetworkServices#rdns / #set_rdns (service/{id}/rdns)')
        end

        # Set VM rDNS
        # @deprecated Not available in the HiTechCloud User API (POST service/{id}/vms/{vmid}/rdns is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def set_vm_rdns(_id, _vmid, _data)
          not_available('CloudInstance#set_vm_rdns', 'POST service/{id}/vms/{vmid}/rdns', 'use NetworkServices#rdns / #set_rdns (service/{id}/rdns)')
        end

        # Rebuild network
        # @deprecated Not available in the HiTechCloud User API (POST service/{id}/vms/{vmid}/rebuild_network is not in openapi.json);
        #   raises EndpointNotAvailableError without sending a request.
        def rebuild_network(_id, _vmid)
          not_available('CloudInstance#rebuild_network', 'POST service/{id}/vms/{vmid}/rebuild_network')
        end
    end
  end
end
