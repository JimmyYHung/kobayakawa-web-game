---
name: generic-security-best-practices
description: Comprehensive security best practices covering input validation, output encoding, authentication, session management, access control, cryptography, error handling, data protection, communication security, system configuration, database security, file management, and memory management across Python, Java, JavaScript, C#, TypeScript, and Ruby.
---

# Security Best Practices Guide

A comprehensive guide to secure coding practices across multiple programming languages with practical examples and implementation recommendations.

---

## 1. Code Security

### 1.1 Never Hardcode Secrets

**Problem:** Hardcoded credentials in source code can be exposed through version control, decompilation, or code sharing.

**Solution:** Use environment variables, secrets management services, or configuration files (excluded from version control).

**Python:**

```python
# ❌ BAD - Hardcoded credentials
api_key = "sk-1234567890abcdef"
db_password = "MyP@ssw0rd123"

# ✅ GOOD - Environment variables
import os
api_key = os.getenv('API_KEY')
db_password = os.getenv('DB_PASSWORD')

# ✅ GOOD - Using python-dotenv
from dotenv import load_dotenv
load_dotenv()
api_key = os.getenv('API_KEY')
```

**Java:**

```java
// ❌ BAD - Hardcoded credentials
String apiKey = "sk-1234567890abcdef";

// ✅ GOOD - Environment variables
String apiKey = System.getenv("API_KEY");

// ✅ GOOD - Properties file
Properties props = new Properties();
props.load(new FileInputStream("config.properties"));
String apiKey = props.getProperty("api.key");
```

**JavaScript/Node.js:**

```javascript
// ❌ BAD - Hardcoded credentials
const apiKey = "sk-1234567890abcdef"

// ✅ GOOD - Environment variables
const apiKey = process.env.API_KEY

// ✅ GOOD - Using dotenv
require("dotenv").config()
const apiKey = process.env.API_KEY
```

**C#:**

```csharp
// ❌ BAD - Hardcoded credentials
string apiKey = "sk-1234567890abcdef";

// ✅ GOOD - Environment variables
string apiKey = Environment.GetEnvironmentVariable("API_KEY");

// ✅ GOOD - User Secrets (development)
// dotnet user-secrets set "ApiKey" "your-key"
string apiKey = configuration["ApiKey"];

// ✅ GOOD - Azure Key Vault (production)
var client = new SecretClient(vaultUri, new DefaultAzureCredential());
KeyVaultSecret secret = await client.GetSecretAsync("ApiKey");
```

**TypeScript:**

```typescript
// ❌ BAD - Hardcoded credentials
const apiKey: string = "sk-1234567890abcdef"

// ✅ GOOD - Environment variables with type safety
const apiKey: string | undefined = process.env.API_KEY
if (!apiKey) {
	throw new Error("API_KEY environment variable is required")
}
```

**Tools:** HashiCorp Vault, AWS Secrets Manager, Azure Key Vault, Google Secret Manager

---

### 1.2 Input Validation

**Principle:** Never trust user input. Always validate, sanitize, and encode data.

**Python:**

```python
import re
from html import escape

# ✅ Validate email
def validate_email(email: str) -> bool:
    pattern = r'^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$'
    return bool(re.match(pattern, email))

# ✅ Sanitize HTML
def sanitize_html(user_input: str) -> str:
    return escape(user_input)

# ✅ Validate numeric input
def get_valid_age(age_input: str) -> int:
    try:
        age = int(age_input)
        if 0 <= age <= 150:
            return age
        raise ValueError("Age out of range")
    except ValueError:
        raise ValueError("Invalid age format")
```

**Java:**

```java
import org.apache.commons.validator.routines.EmailValidator;
import org.owasp.encoder.Encode;

// ✅ Validate email
public boolean validateEmail(String email) {
    EmailValidator validator = EmailValidator.getInstance();
    return validator.isValid(email);
}

// ✅ Sanitize for HTML context
public String sanitizeHtml(String userInput) {
    return Encode.forHtml(userInput);
}

// ✅ Validate numeric range
public int validateAge(String input) throws IllegalArgumentException {
    try {
        int age = Integer.parseInt(input);
        if (age < 0 || age > 150) {
            throw new IllegalArgumentException("Age out of range");
        }
        return age;
    } catch (NumberFormatException e) {
        throw new IllegalArgumentException("Invalid age format");
    }
}
```

**JavaScript:**

```javascript
// ✅ Validate email
function validateEmail(email) {
	const pattern = /^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$/
	return pattern.test(email)
}

// ✅ Sanitize HTML (use DOMPurify library)
import DOMPurify from "dompurify"
const clean = DOMPurify.sanitize(userInput)

// ✅ Validate and parse JSON safely
function parseJsonSafely(jsonString) {
	try {
		return JSON.parse(jsonString)
	} catch (e) {
		throw new Error("Invalid JSON format")
	}
}
```

**C#:**

```csharp
using System.Text.RegularExpressions;
using System.Web;

// ✅ Validate email
public bool ValidateEmail(string email)
{
    var pattern = @"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$";
    return Regex.IsMatch(email, pattern);
}

// ✅ Sanitize HTML
public string SanitizeHtml(string userInput)
{
    return HttpUtility.HtmlEncode(userInput);
}

// ✅ Validate numeric input with range
public int ValidateAge(string input)
{
    if (!int.TryParse(input, out int age))
    {
        throw new ArgumentException("Invalid age format");
    }
    if (age < 0 || age > 150)
    {
        throw new ArgumentException("Age out of range");
    }
    return age;
}
```

---

### 1.3 SQL Injection Prevention

**Principle:** Always use parameterized queries or ORM frameworks. Never concatenate user input into SQL strings.

**Python (with psycopg2):**

```python
import psycopg2

# ❌ BAD - SQL Injection vulnerable
def get_user_bad(username):
    query = f"SELECT * FROM users WHERE username = '{username}'"
    cursor.execute(query)  # Vulnerable!

# ✅ GOOD - Parameterized query
def get_user_good(username):
    query = "SELECT * FROM users WHERE username = %s"
    cursor.execute(query, (username,))

# ✅ GOOD - Using ORM (SQLAlchemy)
from sqlalchemy.orm import Session
def get_user_orm(session: Session, username: str):
    return session.query(User).filter(User.username == username).first()
```

**Java (JDBC):**

```java
// ❌ BAD - SQL Injection vulnerable
public User getUserBad(String username) {
    String query = "SELECT * FROM users WHERE username = '" + username + "'";
    Statement stmt = connection.createStatement();
    ResultSet rs = stmt.executeQuery(query);  // Vulnerable!
}

// ✅ GOOD - Prepared statement
public User getUserGood(String username) throws SQLException {
    String query = "SELECT * FROM users WHERE username = ?";
    PreparedStatement pstmt = connection.prepareStatement(query);
    pstmt.setString(1, username);
    ResultSet rs = pstmt.executeQuery();
}

// ✅ GOOD - Using JPA/Hibernate
@Repository
public interface UserRepository extends JpaRepository<User, Long> {
    User findByUsername(String username);
}
```

**JavaScript (Node.js with PostgreSQL):**

```javascript
// ❌ BAD - SQL Injection vulnerable
async function getUserBad(username) {
	const query = `SELECT * FROM users WHERE username = '${username}'`
	const result = await pool.query(query) // Vulnerable!
}

// ✅ GOOD - Parameterized query
async function getUserGood(username) {
	const query = "SELECT * FROM users WHERE username = $1"
	const result = await pool.query(query, [username])
}

// ✅ GOOD - Using ORM (Sequelize)
const user = await User.findOne({
	where: { username: username },
})
```

**C# (Entity Framework):**

```csharp
// ❌ BAD - SQL Injection vulnerable
public User GetUserBad(string username)
{
    var query = $"SELECT * FROM Users WHERE Username = '{username}'";
    return context.Users.FromSqlRaw(query).FirstOrDefault();  // Vulnerable!
}

// ✅ GOOD - Parameterized query
public User GetUserGood(string username)
{
    return context.Users
        .FromSqlInterpolated($"SELECT * FROM Users WHERE Username = {username}")
        .FirstOrDefault();
}

// ✅ GOOD - Using LINQ
public User GetUserLinq(string username)
{
    return context.Users
        .Where(u => u.Username == username)
        .FirstOrDefault();
}
```

---

### 1.4 Authentication and Authorization

**Python (Flask with JWT):**

```python
from flask import Flask, request, jsonify
from flask_jwt_extended import JWTManager, create_access_token, jwt_required, get_jwt_identity
import bcrypt

app = Flask(__name__)
app.config['JWT_SECRET_KEY'] = os.getenv('JWT_SECRET_KEY')
jwt = JWTManager(app)

# ✅ Hash passwords
def hash_password(password: str) -> str:
    salt = bcrypt.gensalt()
    return bcrypt.hashpw(password.encode('utf-8'), salt).decode('utf-8')

# ✅ Verify password
def verify_password(password: str, hashed: str) -> bool:
    return bcrypt.checkpw(password.encode('utf-8'), hashed.encode('utf-8'))

# ✅ Protected route
@app.route('/protected', methods=['GET'])
@jwt_required()
def protected():
    current_user = get_jwt_identity()
    return jsonify(logged_in_as=current_user)
```

**Java (Spring Security):**

```java
import org.springframework.security.crypto.bcrypt.BCryptPasswordEncoder;
import org.springframework.security.config.annotation.web.builders.HttpSecurity;

@Configuration
@EnableWebSecurity
public class SecurityConfig extends WebSecurityConfigurerAdapter {

    @Bean
    public BCryptPasswordEncoder passwordEncoder() {
        return new BCryptPasswordEncoder();
    }

    @Override
    protected void configure(HttpSecurity http) throws Exception {
        http
            .authorizeRequests()
                .antMatchers("/public/**").permitAll()
                .antMatchers("/admin/**").hasRole("ADMIN")
                .anyRequest().authenticated()
            .and()
            .oauth2Login();
    }
}
```

**JavaScript (Express with Passport):**

```javascript
const bcrypt = require("bcrypt")
const jwt = require("jsonwebtoken")

// ✅ Hash password
async function hashPassword(password) {
	const saltRounds = 10
	return await bcrypt.hash(password, saltRounds)
}

// ✅ Verify password
async function verifyPassword(password, hash) {
	return await bcrypt.compare(password, hash)
}

// ✅ Authentication middleware
function authenticateToken(req, res, next) {
	const token = req.headers["authorization"]?.split(" ")[1]
	if (!token) return res.sendStatus(401)

	jwt.verify(token, process.env.JWT_SECRET, (err, user) => {
		if (err) return res.sendStatus(403)
		req.user = user
		next()
	})
}

// ✅ Protected route
app.get("/protected", authenticateToken, (req, res) => {
	res.json({ message: "Protected data", user: req.user })
})
```

**C# (ASP.NET Core Identity):**

```csharp
using Microsoft.AspNetCore.Identity;
using Microsoft.AspNetCore.Authorization;

public class AuthController : ControllerBase
{
    private readonly UserManager<ApplicationUser> _userManager;
    private readonly SignInManager<ApplicationUser> _signInManager;

    // ✅ Register with password hashing (automatic)
    public async Task<IActionResult> Register(RegisterModel model)
    {
        var user = new ApplicationUser { UserName = model.Email };
        var result = await _userManager.CreateAsync(user, model.Password);
        return result.Succeeded ? Ok() : BadRequest(result.Errors);
    }

    // ✅ Protected endpoint
    [Authorize(Roles = "Admin")]
    [HttpGet("admin")]
    public IActionResult AdminOnly()
    {
        return Ok("Admin access granted");
    }
}
```

---

## 2. Dependency Management

### 2.1 Keep Dependencies Updated

**Python (pip):**

```bash
# Check for outdated packages
pip list --outdated

# Update packages
pip install --upgrade package-name

# Use requirements.txt with pinned versions
pip freeze > requirements.txt

# Use safety to check for vulnerabilities
pip install safety
safety check
```

**Java (Maven):**

```xml
<!-- Use OWASP Dependency-Check -->
<plugin>
    <groupId>org.owasp</groupId>
    <artifactId>dependency-check-maven</artifactId>
    <version>8.4.0</version>
    <executions>
        <execution>
            <goals>
                <goal>check</goal>
            </goals>
        </execution>
    </executions>
</plugin>
```

```bash
# Check for updates
mvn versions:display-dependency-updates

# Run security scan
mvn org.owasp:dependency-check-maven:check
```

**JavaScript (npm):**

```bash
# Check for vulnerabilities
npm audit

# Fix vulnerabilities automatically
npm audit fix

# Use npm-check-updates
npx npm-check-updates -u

# Use Snyk for advanced scanning
npx snyk test
```

**C# (NuGet):**

```bash
# Check for outdated packages
dotnet list package --outdated

# Update packages
dotnet add package PackageName

# Enable vulnerability scanning
dotnet list package --vulnerable
```

### 2.2 Lock Files

Always commit lock files to ensure reproducible builds:

- **Python:** `Pipfile.lock`, `poetry.lock`
- **Java:** `pom.xml` with specific versions
- **JavaScript:** `package-lock.json`, `yarn.lock`
- **C#:** `packages.lock.json`

---

## 3. Data Protection

### 3.1 Encryption at Rest

**Python:**

```python
from cryptography.fernet import Fernet

# ✅ Encrypt sensitive data
def encrypt_data(data: str, key: bytes) -> bytes:
    f = Fernet(key)
    return f.encrypt(data.encode())

def decrypt_data(encrypted_data: bytes, key: bytes) -> str:
    f = Fernet(key)
    return f.decrypt(encrypted_data).decode()

# Generate and store key securely
key = Fernet.generate_key()
# Store key in environment variable or secrets manager
```

**Java:**

```java
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

public class EncryptionUtil {
    private static final String ALGORITHM = "AES/GCM/NoPadding";
    private static final int GCM_TAG_LENGTH = 128;

    public byte[] encrypt(String data, SecretKey key) throws Exception {
        Cipher cipher = Cipher.getInstance(ALGORITHM);
        GCMParameterSpec parameterSpec = new GCMParameterSpec(GCM_TAG_LENGTH, generateIV());
        cipher.init(Cipher.ENCRYPT_MODE, key, parameterSpec);
        return cipher.doFinal(data.getBytes());
    }
}
```

**JavaScript (Node.js):**

```javascript
const crypto = require("crypto")

// ✅ Encrypt data
function encrypt(text, key) {
	const iv = crypto.randomBytes(16)
	const cipher = crypto.createCipheriv("aes-256-gcm", key, iv)
	let encrypted = cipher.update(text, "utf8", "hex")
	encrypted += cipher.final("hex")
	const authTag = cipher.getAuthTag()
	return { encrypted, iv: iv.toString("hex"), authTag: authTag.toString("hex") }
}

function decrypt(encrypted, key, iv, authTag) {
	const decipher = crypto.createDecipheriv("aes-256-gcm", key, Buffer.from(iv, "hex"))
	decipher.setAuthTag(Buffer.from(authTag, "hex"))
	let decrypted = decipher.update(encrypted, "hex", "utf8")
	decrypted += decipher.final("utf8")
	return decrypted
}
```

**C#:**

```csharp
using System.Security.Cryptography;

public class EncryptionService
{
    public byte[] Encrypt(string plainText, byte[] key)
    {
        using (Aes aes = Aes.Create())
        {
            aes.Key = key;
            aes.GenerateIV();

            ICryptoTransform encryptor = aes.CreateEncryptor(aes.Key, aes.IV);

            using (MemoryStream ms = new MemoryStream())
            {
                ms.Write(aes.IV, 0, aes.IV.Length);
                using (CryptoStream cs = new CryptoStream(ms, encryptor, CryptoStreamMode.Write))
                using (StreamWriter sw = new StreamWriter(cs))
                {
                    sw.Write(plainText);
                }
                return ms.ToArray();
            }
        }
    }
}
```

### 3.2 HTTPS and Secure Headers

**Express.js (Node.js):**

```javascript
const helmet = require("helmet")
const express = require("express")
const app = express()

// ✅ Use Helmet for security headers
app.use(helmet())

// ✅ Custom security headers
app.use((req, res, next) => {
	res.setHeader("Strict-Transport-Security", "max-age=31536000; includeSubDomains")
	res.setHeader("X-Content-Type-Options", "nosniff")
	res.setHeader("X-Frame-Options", "DENY")
	res.setHeader("Content-Security-Policy", "default-src 'self'")
	next()
})
```

**ASP.NET Core (C#):**

```csharp
public void Configure(IApplicationBuilder app)
{
    app.UseHsts(); // HTTP Strict Transport Security
    app.UseHttpsRedirection();

    app.Use(async (context, next) =>
    {
        context.Response.Headers.Add("X-Content-Type-Options", "nosniff");
        context.Response.Headers.Add("X-Frame-Options", "DENY");
        context.Response.Headers.Add("Content-Security-Policy", "default-src 'self'");
        await next();
    });
}
```

**Java (Spring Boot):**

```java
@Configuration
public class SecurityConfig {
    @Bean
    public SecurityFilterChain filterChain(HttpSecurity http) throws Exception {
        http.headers()
            .contentSecurityPolicy("default-src 'self'")
            .and()
            .frameOptions().deny()
            .and()
            .xssProtection().block(true);
        return http.build();
    }
}
```

---

## 4. API Security

### 4.1 Rate Limiting

**Python (Flask):**

```python
from flask_limiter import Limiter
from flask_limiter.util import get_remote_address

limiter = Limiter(
    app,
    key_func=get_remote_address,
    default_limits=["200 per day", "50 per hour"]
)

@app.route("/api/resource")
@limiter.limit("10 per minute")
def api_resource():
    return jsonify({"data": "protected"})
```

**JavaScript (Express):**

```javascript
const rateLimit = require("express-rate-limit")

const limiter = rateLimit({
	windowMs: 15 * 60 * 1000, // 15 minutes
	max: 100, // limit each IP to 100 requests per windowMs
})

app.use("/api/", limiter)
```

**Java (Spring Boot):**

```java
import io.github.bucket4j.Bucket;
import io.github.bucket4j.Bandwidth;

@Component
public class RateLimitInterceptor implements HandlerInterceptor {
    private final Map<String, Bucket> cache = new ConcurrentHashMap<>();

    @Override
    public boolean preHandle(HttpServletRequest request, HttpServletResponse response, Object handler) {
        String ip = request.getRemoteAddr();
        Bucket bucket = resolveBucket(ip);

        if (bucket.tryConsume(1)) {
            return true;
        } else {
            response.setStatus(429);
            return false;
        }
    }
}
```

### 4.2 CORS Configuration

**Express.js:**

```javascript
const cors = require("cors")

// ✅ Configure CORS properly
app.use(
	cors({
		origin: ["https://trusted-domain.com"],
		methods: ["GET", "POST", "PUT", "DELETE"],
		allowedHeaders: ["Content-Type", "Authorization"],
		credentials: true,
		maxAge: 86400,
	}),
)
```

**ASP.NET Core:**

```csharp
services.AddCors(options =>
{
    options.AddPolicy("AllowSpecificOrigin",
        builder => builder
            .WithOrigins("https://trusted-domain.com")
            .AllowAnyMethod()
            .AllowAnyHeader()
            .AllowCredentials());
});

app.UseCors("AllowSpecificOrigin");
```

---

## 5. Development Practices

### 5.1 Static Code Analysis

**Python:**

```bash
# Bandit for security issues
bandit -r your_project/

# Pylint
pylint your_project/

# Type checking
mypy your_project/
```

**Java:**

```bash
# SpotBugs
mvn spotbugs:check

# SonarQube
mvn sonar:sonar
```

**JavaScript/TypeScript:**

```bash
# ESLint with security plugin
npm install --save-dev eslint eslint-plugin-security

# Run ESLint
npx eslint . --ext .js,.ts
```

**C#:**

```bash
# Security Code Scan
dotnet add package SecurityCodeScan.VS2019

# Roslyn Analyzers
dotnet add package Microsoft.CodeAnalysis.NetAnalyzers
```

### 5.2 CI/CD Security Integration

**GitHub Actions Example:**

```yaml
name: Security Scan

on: [push, pull_request]

jobs:
    security:
        runs-on: ubuntu-latest
        steps:
            - uses: actions/checkout@v3

            - name: Run Snyk Security Scan
              uses: snyk/actions/node@master
              env:
                  SNYK_TOKEN: ${{ secrets.SNYK_TOKEN }}

            - name: Run OWASP Dependency Check
              uses: dependency-check/Dependency-Check_Action@main

            - name: Static Code Analysis
              run: |
                  npm install -g eslint
                  eslint . --ext .js,.ts
```

---

## 6. Additional Security Considerations

### 6.1 Session Management

- Use secure, httpOnly, and sameSite cookies
- Implement session timeout
- Regenerate session IDs after login
- Use CSRF tokens for state-changing operations

### 6.2 Logging and Monitoring

- Log security events (failed logins, access attempts)
- Never log sensitive data (passwords, tokens, PII)
- Implement centralized logging
- Set up alerts for suspicious activities

### 6.3 Error Handling

- Don't expose stack traces to users
- Use generic error messages for authentication failures
- Log detailed errors server-side
- Implement proper exception handling

---

## Summary Checklist

- [ ] No hardcoded secrets or credentials
- [ ] All user input validated and sanitized
- [ ] Parameterized queries for database access
- [ ] Strong authentication and authorization implemented
- [ ] Dependencies regularly updated and scanned
- [ ] Sensitive data encrypted at rest and in transit
- [ ] HTTPS enforced with secure headers
- [ ] Rate limiting and CORS properly configured
- [ ] Static code analysis in CI/CD pipeline
- [ ] Security logging and monitoring enabled
- [ ] Regular security audits conducted
- [ ] Incident response plan documented

## Classification

```yaml
category: security-risk
tags:
    - security
    - security-review
description: "Comprehensive security best practices covering input validation, output encoding, authentication, session management, access control, cryptography, error handling, data protection, communication security, system configuration, database security, file management, and memory management across Python, Java, JavaScript, C#, TypeScript, and Ruby."
```
