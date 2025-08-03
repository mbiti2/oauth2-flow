import { useState, useEffect } from 'react'
import './App.css'
import axios from 'axios'

const API_BASE_URL = 'http://localhost:3000/api'

// Configure axios defaults
axios.defaults.withCredentials = true

function App() {
  const [isAuthenticated, setIsAuthenticated] = useState(false)
  const [userInfo, setUserInfo] = useState(null)
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState(null)
  const [showLoginPage, setShowLoginPage] = useState(true)
  const [loginForm, setLoginForm] = useState({
    email: '',
    password: ''
  })
  const [registerForm, setRegisterForm] = useState({
    firstName: '',
    lastName: '',
    email: '',
    password: '',
    confirmPassword: ''
  })
  const [showRegisterForm, setShowRegisterForm] = useState(false)
  const [formErrors, setFormErrors] = useState({})

  useEffect(() => {
    // Check if we're returning from OAuth callback
    const urlParams = new URLSearchParams(window.location.search)
    const code = urlParams.get('code')
    const state = urlParams.get('state')

    if (code && state) {
      handleCallback(code, state)
    } else {
      // Check if user is already authenticated
      const accessToken = localStorage.getItem('access_token')
      const userInfoStr = localStorage.getItem('user_info')
      
      if (accessToken && userInfoStr) {
        try {
          const userInfo = JSON.parse(userInfoStr)
          setIsAuthenticated(true)
          setUserInfo(userInfo)
        } catch (err) {
          console.error('Failed to parse user info:', err)
          // Clear invalid data
          localStorage.removeItem('access_token')
          localStorage.removeItem('user_info')
        }
      }
    }
  }, [])

  const handleLogin = async () => {
    try {
      setLoading(true)
      setError(null)
      
      const response = await axios.get(`${API_BASE_URL}/login`)
      const { auth_url } = response.data
      
      // Store state in localStorage for verification
      localStorage.setItem('oauth_state', response.data.state)
      
      // Redirect to Keycloak
      window.location.href = auth_url
    } catch (err) {
      setError('Failed to initiate login: ' + (err.response?.data?.error || err.message))
      setLoading(false)
    }
  }

  const handleCallback = async (code, state) => {
    try {
      setLoading(true)
      setError(null)
      
      // Verify state parameter
      const storedState = localStorage.getItem('oauth_state')
      if (state !== storedState) {
        throw new Error('Invalid state parameter')
      }
      
      const response = await axios.get(`${API_BASE_URL}/callback`, {
        params: { code, state }
      })
      
      // Store access token
      localStorage.setItem('access_token', response.data.access_token)
      setIsAuthenticated(true)
      setShowLoginPage(false)
      
      // Clear URL parameters
      window.history.replaceState({}, document.title, window.location.pathname)
      
      // Get user info
      await fetchUserInfo()
      
    } catch (err) {
      setError('Authentication failed: ' + (err.response?.data?.error || err.message))
    } finally {
      setLoading(false)
    }
  }

  const handleFormLogin = async (e) => {
    e.preventDefault()
    
    // Basic validation
    if (!loginForm.email || !loginForm.password) {
      setFormErrors({ general: 'Please fill in all fields' })
      return
    }

    try {
      setLoading(true)
      setError(null)
      setFormErrors({})
      
      const response = await axios.post(`${API_BASE_URL}/auth/login`, {
        email: loginForm.email,
        password: loginForm.password
      })
      
      // Store user info and token
      localStorage.setItem('access_token', response.data.token)
      localStorage.setItem('user_info', JSON.stringify(response.data.user))
      setIsAuthenticated(true)
      setShowLoginPage(false)
      setUserInfo(response.data.user)
      
    } catch (err) {
      if (err.response?.status === 401) {
        setFormErrors({ general: 'Invalid email or password' })
      } else {
        setFormErrors({ general: 'Login failed: ' + (err.response?.data?.error || err.message) })
      }
    } finally {
      setLoading(false)
    }
  }

  const handleFormRegister = async (e) => {
    e.preventDefault()
    
    // Validation
    const errors = {}
    if (!registerForm.firstName) errors.firstName = 'First name is required'
    if (!registerForm.lastName) errors.lastName = 'Last name is required'
    if (!registerForm.email) errors.email = 'Email is required'
    if (!registerForm.password) errors.password = 'Password is required'
    if (registerForm.password !== registerForm.confirmPassword) {
      errors.confirmPassword = 'Passwords do not match'
    }
    if (registerForm.password.length < 6) {
      errors.password = 'Password must be at least 6 characters'
    }

    if (Object.keys(errors).length > 0) {
      setFormErrors(errors)
      return
    }

    try {
      setLoading(true)
      setError(null)
      setFormErrors({})
      
      const response = await axios.post(`${API_BASE_URL}/auth/register`, {
        first_name: registerForm.firstName,
        last_name: registerForm.lastName,
        email: registerForm.email,
        password: registerForm.password
      })
      
      // Store user info and token
      localStorage.setItem('access_token', response.data.token)
      localStorage.setItem('user_info', JSON.stringify(response.data.user))
      setIsAuthenticated(true)
      setShowLoginPage(false)
      setUserInfo(response.data.user)
      
    } catch (err) {
      if (err.response?.status === 409) {
        setFormErrors({ general: 'User with this email already exists' })
      } else if (err.response?.status === 400) {
        setFormErrors({ general: err.response.data.error })
      } else {
        setFormErrors({ general: 'Registration failed: ' + (err.response?.data?.error || err.message) })
      }
    } finally {
      setLoading(false)
    }
  }

  const fetchUserInfo = async () => {
    try {
      const accessToken = localStorage.getItem('access_token')
      if (!accessToken) return
      
      const response = await axios.get(`${API_BASE_URL}/userinfo`, {
        headers: {
          'Authorization': `Bearer ${accessToken}`
        }
      })
      
      setUserInfo(response.data)
    } catch (err) {
      console.error('Failed to fetch user info:', err)
      if (err.response?.status === 401) {
        // Token is invalid, clear it and redirect to login
        localStorage.removeItem('access_token')
        localStorage.removeItem('oauth_state')
        localStorage.removeItem('user_info')
        setIsAuthenticated(false)
        setUserInfo(null)
        setShowLoginPage(true)
        setError('Session expired. Please login again.')
      }
    }
  }

  const handleLogout = async () => {
    try {
      await axios.get(`${API_BASE_URL}/logout`)
    } catch (err) {
      console.error('Logout error:', err)
    } finally {
      // Clear local storage
      localStorage.removeItem('access_token')
      localStorage.removeItem('oauth_state')
      localStorage.removeItem('user_info')
      setIsAuthenticated(false)
      setUserInfo(null)
      setShowLoginPage(true)
    }
  }

  const handleGetUserInfo = async () => {
    await fetchUserInfo()
  }

  const handleCreateAccount = () => {
    // Redirect to Keycloak registration page
    const registrationUrl = 'http://localhost:8080/realms/rust-client/protocol/openid-connect/registrations?client_id=rust&response_type=code&scope=openid&redirect_uri=http://localhost:5173/callback'
    window.location.href = registrationUrl
  }

  const handleBackToLogin = () => {
    setShowLoginPage(true)
    setError(null)
    setFormErrors({})
    setShowRegisterForm(false)
  }

  const toggleRegisterForm = () => {
    setShowRegisterForm(!showRegisterForm)
    setFormErrors({})
    setError(null)
  }

  if (loading) {
  return (
      <div className="app">
        <div className="loading-container">
          <div className="loading-spinner"></div>
          <p>Loading...</p>
        </div>
      </div>
    )
  }

  if (!isAuthenticated || showLoginPage) {
    return (
      <div className="app">
        <header className="app-header">
          <h1>Welcome to OAuth2 Demo</h1>
          <p>Rust Axum Backend + React Frontend</p>
        </header>

        <main className="app-main">
          {error && (
            <div className="error-message">
              <h3>Error</h3>
              <p>{error}</p>
              <button onClick={() => setError(null)}>Dismiss</button>
            </div>
          )}

          <div className="login-section">
            <h2>Sign In to Your Account</h2>
            
            {!showRegisterForm ? (
              // Login Form
              <form onSubmit={handleFormLogin} className="auth-form">
                <div className="form-group">
                  <label htmlFor="email">Email Address</label>
                  <input
                    type="email"
                    id="email"
                    value={loginForm.email}
                    onChange={(e) => setLoginForm({...loginForm, email: e.target.value})}
                    placeholder="Enter your email"
                    required
                  />
                  {formErrors.email && <span className="error-text">{formErrors.email}</span>}
                </div>

                <div className="form-group">
                  <label htmlFor="password">Password</label>
                  <input
                    type="password"
                    id="password"
                    value={loginForm.password}
                    onChange={(e) => setLoginForm({...loginForm, password: e.target.value})}
                    placeholder="Enter your password"
                    required
                  />
                  {formErrors.password && <span className="error-text">{formErrors.password}</span>}
                </div>

                {formErrors.general && (
                  <div className="error-text general-error">{formErrors.general}</div>
                )}

                <button type="submit" className="login-button" disabled={loading}>
                  {loading ? 'Signing In...' : 'Sign In'}
                </button>

                <div className="form-divider">
                  <span>or</span>
                </div>

                <button 
                  type="button"
                  onClick={handleLogin} 
                  disabled={loading}
                  className="keycloak-button"
                >
                  {loading ? 'Connecting...' : 'Login with Keycloak'}
                </button>

                <div className="form-footer">
                  <p>Don't have an account? 
                    <button 
                      type="button" 
                      onClick={toggleRegisterForm}
                      className="link-button"
                    >
                      Create one here
                    </button>
                  </p>
                </div>
              </form>
            ) : (
              // Register Form
              <form onSubmit={handleFormRegister} className="auth-form">
                <div className="form-row">
                  <div className="form-group">
                    <label htmlFor="firstName">First Name</label>
                    <input
                      type="text"
                      id="firstName"
                      value={registerForm.firstName}
                      onChange={(e) => setRegisterForm({...registerForm, firstName: e.target.value})}
                      placeholder="Enter your first name"
                      required
                    />
                    {formErrors.firstName && <span className="error-text">{formErrors.firstName}</span>}
                  </div>

                  <div className="form-group">
                    <label htmlFor="lastName">Last Name</label>
                    <input
                      type="text"
                      id="lastName"
                      value={registerForm.lastName}
                      onChange={(e) => setRegisterForm({...registerForm, lastName: e.target.value})}
                      placeholder="Enter your last name"
                      required
                    />
                    {formErrors.lastName && <span className="error-text">{formErrors.lastName}</span>}
                  </div>
                </div>

                <div className="form-group">
                  <label htmlFor="registerEmail">Email Address</label>
                  <input
                    type="email"
                    id="registerEmail"
                    value={registerForm.email}
                    onChange={(e) => setRegisterForm({...registerForm, email: e.target.value})}
                    placeholder="Enter your email"
                    required
                  />
                  {formErrors.email && <span className="error-text">{formErrors.email}</span>}
                </div>

                <div className="form-group">
                  <label htmlFor="registerPassword">Password</label>
                  <input
                    type="password"
                    id="registerPassword"
                    value={registerForm.password}
                    onChange={(e) => setRegisterForm({...registerForm, password: e.target.value})}
                    placeholder="Enter your password"
                    required
                  />
                  {formErrors.password && <span className="error-text">{formErrors.password}</span>}
                </div>

                <div className="form-group">
                  <label htmlFor="confirmPassword">Confirm Password</label>
                  <input
                    type="password"
                    id="confirmPassword"
                    value={registerForm.confirmPassword}
                    onChange={(e) => setRegisterForm({...registerForm, confirmPassword: e.target.value})}
                    placeholder="Confirm your password"
                    required
                  />
                  {formErrors.confirmPassword && <span className="error-text">{formErrors.confirmPassword}</span>}
                </div>

                {formErrors.general && (
                  <div className="error-text general-error">{formErrors.general}</div>
                )}

                <button type="submit" className="register-button" disabled={loading}>
                  {loading ? 'Creating Account...' : 'Create Account'}
                </button>

                <div className="form-divider">
                  <span>or</span>
                </div>

                <button 
                  type="button"
                  onClick={handleLogin}
                  className="keycloak-button"
                >
                  Login with Keycloak
                </button>

                <div className="form-footer">
                  <p>Already have an account? 
                    <button 
                      type="button" 
                      onClick={toggleRegisterForm}
                      className="link-button"
                    >
                      Sign in here
        </button>
                  </p>
                </div>
              </form>
            )}

            <div className="login-info">
              <h3>About This Demo</h3>
              <p>This demonstrates the OAuth2 Authorization Code Flow using:</p>
              <ul>
                <li>Rust Axum backend API</li>
                <li>React frontend</li>
                <li>Keycloak authorization server</li>
                <li>PostgreSQL database for persistence</li>
              </ul>
              <p><strong>Features:</strong> Traditional login/registration and OAuth2 authentication</p>
            </div>
          </div>
        </main>

        <footer className="app-footer">
          <p>OAuth2 Demo - Rust Axum + React + Keycloak</p>
        </footer>
      </div>
    )
  }

  return (
    <div className="app">
      <header className="app-header">
        <h1>OAuth2 Authorization Code Flow</h1>
        <p>Rust Axum Backend + React Frontend</p>
      </header>

      <main className="app-main">
        {error && (
          <div className="error-message">
            <h3>Error</h3>
            <p>{error}</p>
            <button onClick={() => setError(null)}>Dismiss</button>
          </div>
        )}

        <div className="authenticated-section">
          <h2>Authentication Successful!</h2>
          <p>You have successfully authenticated with Keycloak.</p>
          
          <div className="user-info-section">
            <h3>User Information</h3>
            {userInfo ? (
              <div className="user-info">
                <p><strong>User ID:</strong> {userInfo.sub}</p>
                {userInfo.name && <p><strong>Name:</strong> {userInfo.name}</p>}
                {userInfo.email && <p><strong>Email:</strong> {userInfo.email}</p>}
                {userInfo.preferred_username && (
                  <p><strong>Username:</strong> {userInfo.preferred_username}</p>
                )}
                {userInfo.email_verified !== undefined && (
                  <p><strong>Email Verified:</strong> {userInfo.email_verified ? 'Yes' : 'No'}</p>
                )}
              </div>
            ) : (
              <p>No user information available</p>
            )}
            
            <button onClick={handleGetUserInfo} className="secondary-button">
              Refresh User Info
            </button>
          </div>
          
          <div className="action-buttons">
            <button onClick={handleLogout} className="logout-button">
              Logout
            </button>
            <button onClick={handleBackToLogin} className="secondary-button">
              Back to Login
            </button>
          </div>
        </div>
      </main>

      <footer className="app-footer">
        <p>OAuth2 Demo - Rust Axum + React + Keycloak</p>
      </footer>
    </div>
  )
}

export default App
