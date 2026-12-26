module HiTechCloud
  module Resources
    class Auth < Base

        # Login
        def login(email, password)
          @http.post("/login", { "email": email, "password": password })
        end

        # Logout
        def logout
          @http.post("/logout")
        end

        # Refresh token
        def refresh_token
          @http.post("/token")
        end

        # Revoke token
        def revoke_token
          @http.post("/revoke")
        end

        # Password reset
        def password_reset(email)
          @http.post("/passwordreset", { "email": email })
        end

        # Signup
        def signup(email, password, first_name, last_name)
          @http.post("/signup", { "email": email, "password": password, "first_name": first_name, "last_name": last_name })
      end
    end
  end
end
