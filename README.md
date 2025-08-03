# OAuth2 Authorization Code Flow with Rust Axum and React

This project demonstrates a complete OAuth2 Authorization Code Flow implementation using Rust Axum as the backend API and React as the frontend application, with Keycloak as the authorization server and PostgreSQL for data persistence.

## Architecture

- **Backend API**: Rust Axum web server running on port 3000
- **Frontend**: React Vite application running on port 5173
- **Authorization Server**: Keycloak running on port 8080
- **Database**: PostgreSQL running on port 5432 (shared with Keycloak)
- **Network**: All services connected via Docker network `oauth2-network`

## Features

- ✅ Complete OAuth2 Authorization Code Flow
- ✅ State parameter validation for CSRF protection
- ✅ Authorization code exchange for access tokens
- ✅ User info retrieval
- ✅ Modern React frontend with beautiful UI
- ✅ Docker Compose setup with health checks
- ✅ Database persistence for OAuth2 state and tokens
- ✅ RESTful API design
- ✅ Proper token validation and session management

## Database Schema

The application uses PostgreSQL to store OAuth2 state and tokens:

### `oauth_states` table

- Stores OAuth2 state parameters with expiration
- Prevents CSRF attacks
- Auto-expires after 10 minutes

### `oauth_tokens` table

- Stores access tokens linked to state parameters
- Includes token metadata (type, expiration, scope)
- Used for token validation

## Quick Start

### 1. Start the Backend Services

```bash
docker-compose up -d
```

This will start:

- PostgreSQL database (port 5432)
- Keycloak server (port 8080)

### 2. Start the Backend API

```bash
cd oauth2-api
cargo run
```

The backend API will be available at: http://localhost:3000

### 3. Start the Frontend

```bash
cd oauth2-frontend
npm install
npm run dev
```

The frontend will be available at: http://localhost:5173

### 4. Access Keycloak Admin Console

1. Open your browser and go to: http://localhost:8080
2. Click on "Administration Console"
3. Login with:
   - Username: `mbiti`
   - Password: `password`

### 5. Configure Keycloak

#### Create a Realm (Optional)

1. In the admin console, click on the dropdown in the top-left corner
2. Click "Create Realm"
3. Name it `oauth2-demo` (or use the default `master` realm)

#### Create a Client

1. Go to "Clients" in the left sidebar
2. Click "Create"
3. Configure the client:

   - **Client ID**: `oauth2-client`
   - **Client Protocol**: `openid-connect`
   - **Root URL**: `http://localhost:5173`

4. In the "Settings" tab:

   - **Access Type**: `confidential`
   - **Valid Redirect URIs**: `http://localhost:5173/callback`
   - **Web Origins**: `http://localhost:5173`

5. Save the client

#### Get Client Secret

1. Go to the "Credentials" tab of your client
2. Copy the "Secret" value
3. Update the `client_secret` in `oauth2-api/src/main.rs` with this value

#### Create a User (Optional)

1. Go to "Users" in the left sidebar
2. Click "Add User"
3. Fill in the details:
   - **Username**: `testuser`
   - **Email**: `test@example.com`
   - **First Name**: `Test`
   - **Last Name**: `User`
4. Go to the "Credentials" tab and set a password
5. Go to the "Role Mappings" tab and assign the `user` role

### 6. Test the OAuth2 Flow

1. Open your browser and go to: http://localhost:5173
2. Click "Login with Keycloak"
3. You'll be redirected to Keycloak's login page
4. Login with your credentials
5. You'll be redirected back to the React application
6. View your user information

## API Endpoints

| Endpoint        | Method | Description                                     |
| --------------- | ------ | ----------------------------------------------- |
| `/api/health`   | GET    | Health check endpoint                           |
| `/api/login`    | GET    | Initiates OAuth2 authorization flow             |
| `/api/callback` | GET    | Handles OAuth2 callback with authorization code |
| `/api/userinfo` | GET    | Retrieves user information using access token   |
| `/api/logout`   | GET    | Logout endpoint                                 |

## OAuth2 Flow Steps

1. **Authorization Request**: Frontend calls `/api/login` → Backend generates auth URL and stores state in DB
2. **User Authentication**: User logs in at Keycloak
3. **Authorization Grant**: Keycloak redirects back to frontend with authorization code
4. **Token Exchange**: Frontend calls `/api/callback` → Backend exchanges code for access token and stores in DB
5. **Resource Access**: Frontend uses access token to call `/api/userinfo` with Authorization header

## Configuration

### Database Configuration

The backend connects to PostgreSQL using the following default connection string:

```
postgresql://mbiti:password@localhost:5432/keycloak
```

You can override this by setting the `DATABASE_URL` environment variable.

### Keycloak Configuration

- **Admin Username**: `mbiti`
- **Admin Password**: `password`
- **Client ID**: `oauth2-client`
- **Redirect URI**: `http://localhost:5173/callback`

### Backend API Configuration

Update the `OAuthConfig` in `oauth2-api/src/main.rs`:

```rust
let oauth_config = OAuthConfig {
    client_id: "oauth2-client".to_string(),
    client_secret: "your-actual-client-secret".to_string(),
    redirect_uri: "http://localhost:5173/callback".to_string(),
    authorization_endpoint: "http://localhost:8080/realms/master/protocol/openid-connect/auth".to_string(),
    token_endpoint: "http://localhost:8080/realms/master/protocol/openid-connect/token".to_string(),
    userinfo_endpoint: "http://localhost:8080/realms/master/protocol/openid-connect/userinfo".to_string(),
};
```

### Frontend Configuration

The frontend is configured to connect to the backend API at `http://localhost:3000/api`.

## Development

### Backend Development

1. Navigate to the `oauth2-api` directory
2. Run the application:
   ```bash
   cargo run
   ```

### Frontend Development

1. Navigate to the `oauth2-frontend` directory
2. Install dependencies:
   ```bash
   npm install
   ```
3. Run the development server:
   ```bash
   npm run dev
   ```

### Database Development

The database tables are automatically created when the backend starts. You can connect to the database using:

```bash
docker-compose exec postgres psql -U mbiti -d keycloak
```

## Security Considerations

- ✅ State parameter validation prevents CSRF attacks
- ✅ Database storage with expiration for OAuth2 state
- ✅ Secure token storage in database
- ✅ HTTPS should be used in production
- ✅ Client secrets should be stored securely
- ✅ Access tokens should be stored securely
- ✅ Implement proper session management
- ✅ Add rate limiting
- ✅ Add input validation
- ✅ CORS configuration for frontend-backend communication

## Troubleshooting

### Common Issues

1. **Keycloak not starting**: Check if PostgreSQL is healthy
2. **Client not found**: Ensure client ID matches exactly
3. **Invalid redirect URI**: Check the redirect URI configuration
4. **Invalid client secret**: Update the secret in the Rust code
5. **CORS errors**: Ensure the frontend is running on the correct port
6. **Database connection errors**: Check if PostgreSQL is running and accessible

### Logs

View logs for each service:

```bash
# Keycloak logs
docker-compose logs keycloak

# PostgreSQL logs
docker-compose logs postgres
```

### Database Queries

You can inspect the OAuth2 data in the database:

```sql
-- View OAuth2 states
SELECT * FROM oauth_states ORDER BY created_at DESC;

-- View OAuth2 tokens
SELECT * FROM oauth_tokens ORDER BY created_at DESC;

-- Clean up expired states
DELETE FROM oauth_states WHERE expires_at < NOW();
```

## Production Deployment

For production deployment, consider:

1. **HTTPS**: Use TLS certificates for both frontend and backend
2. **Environment Variables**: Use environment variables for secrets
3. **Database**: Use a production-grade database with proper backups
4. **Monitoring**: Add logging and monitoring
5. **Security**: Implement proper session management
6. **Scaling**: Use load balancers and multiple instances
7. **CORS**: Configure CORS properly for production domains
8. **Database Security**: Use strong passwords and network isolation

## License

This project is for educational purposes. Use at your own risk in production environments.
