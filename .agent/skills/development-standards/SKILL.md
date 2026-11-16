---
name: development-standards
description: Comprehensive development standards covering dependency management, code quality, security, file management, testing, documentation, version control, CI/CD, and code review practices across multiple programming languages (Java, TypeScript, Python, Ruby, Go, C#).
---

# Development Standards

## Dependency Management

### General Principles

- Use latest stable versions of all libraries and dependencies
- Leverage Context7 MCP server to verify compatibility before adding dependencies
- Justify each new dependency with clear business or technical value
- Prefer well-maintained libraries with active communities
- Document version constraints in project files
- Remove unused dependencies regularly
- Use lock files to ensure consistent installations across environments

### Language-Specific Package Management

#### Java

- Use Maven (`pom.xml`) or Gradle (`build.gradle`) for dependency management
- Lock dependencies with Maven's `dependencyManagement` or Gradle's dependency locking
- Utilize Maven Central or internal repository managers
- Keep plugins updated and declare versions explicitly
- Use Bill of Materials (BOM) for consistent dependency versions

#### TypeScript/Node.js

- Use `package.json` with `package-lock.json` (npm) or `yarn.lock` (Yarn)
- Specify exact or compatible versions using semantic versioning
- Use `npm audit` or `yarn audit` for security vulnerability checks
- Leverage `peerDependencies` correctly for library development
- Consider using `npm ci` for consistent CI/CD builds

#### Python

- Use `requirements.txt` or `pyproject.toml` (Poetry, Pipenv)
- Pin exact versions for production deployments
- Use virtual environments (`venv`, `virtualenv`, `conda`)
- Leverage `pip-compile` for dependency resolution
- Document Python version requirements clearly

#### Ruby

- Use `Gemfile` with `Gemfile.lock` for dependency management
- Specify version constraints using pessimistic version operator (`~>`)
- Use Bundler for consistent gem installations
- Keep Ruby version specified in `.ruby-version` or `Gemfile`
- Run `bundle audit` for security checks

#### Go

- Use Go modules (`go.mod`, `go.sum`)
- Run `go mod tidy` to clean up unused dependencies
- Use `go mod vendor` for vendoring if needed
- Specify Go version in `go.mod`

#### C#/.NET

- Use NuGet packages with `*.csproj` or `packages.config`
- Lock dependencies with `packages.lock.json`
- Use central package management for multi-project solutions
- Specify target framework clearly

## Code Quality Standards

### Universal Standards

- Never create duplicate files with suffixes like `_fixed`, `_clean`, `_backup`, etc.
- Work iteratively on existing files (hooks handle commits automatically)
- Include relevant documentation links in code comments
- Use meaningful variable and function names
- Keep functions small and focused on single responsibilities
- Implement proper error handling and logging
- Follow the DRY (Don't Repeat Yourself) principle

### Language-Specific Conventions

#### Java

- Follow Oracle's Java Code Conventions or Google Java Style Guide
- Use camelCase for variables and methods, PascalCase for classes
- Implement proper exception handling with specific exception types
- Use Optional for potentially null values
- Leverage Java Streams for collection operations
- Document public APIs with Javadoc
- Use annotations appropriately (`@Override`, `@Deprecated`, etc.)

```java
// Good: Clear naming and proper exception handling
public Optional<User> findUserById(String userId) throws UserNotFoundException {
    if (userId == null || userId.isEmpty()) {
        throw new IllegalArgumentException("User ID cannot be null or empty");
    }
    return userRepository.findById(userId);
}
```

#### TypeScript

- Follow the official TypeScript style guide or Airbnb JavaScript Style Guide
- Use camelCase for variables/functions, PascalCase for classes/interfaces
- Leverage TypeScript's type system fully (avoid `any`)
- Use interfaces for object shapes, types for unions/intersections
- Implement proper async/await error handling
- Use JSDoc comments for public APIs
- Enable strict mode in `tsconfig.json`

```typescript
// Good: Strong typing and async error handling
async function fetchUser(userId: string): Promise<User> {
	try {
		const response = await userApi.getUser(userId)
		return response.data
	} catch (error) {
		logger.error("Failed to fetch user", { userId, error })
		throw new UserFetchError(`User ${userId} not found`)
	}
}
```

#### Python

- Follow PEP 8 style guide
- Use snake_case for variables and functions, PascalCase for classes
- Use type hints for function signatures (Python 3.5+)
- Implement context managers for resource management
- Use list comprehensions and generator expressions appropriately
- Document with docstrings (Google, NumPy, or Sphinx style)
- Leverage `dataclasses` or `pydantic` for data models

```python
# Good: Type hints and proper error handling
from typing import Optional

def get_user_by_id(user_id: str) -> Optional[User]:
    """
    Retrieve a user by their unique identifier.

    Args:
        user_id: The unique identifier for the user

    Returns:
        User object if found, None otherwise

    Raises:
        ValueError: If user_id is empty or invalid
    """
    if not user_id:
        raise ValueError("User ID cannot be empty")
    return user_repository.find_by_id(user_id)
```

#### Ruby

- Follow the Ruby Style Guide (RuboCop)
- Use snake_case for variables and methods, PascalCase for classes
- Leverage Ruby idioms (blocks, symbols, string interpolation)
- Use `raise` for exceptions, `rescue` for handling
- Implement proper error handling with specific exception classes
- Document with YARD comments
- Use Ruby's standard library effectively

```ruby
# Good: Ruby idioms and proper error handling
def find_user_by_id(user_id)
  raise ArgumentError, 'User ID cannot be nil or empty' if user_id.nil? || user_id.empty?

  user_repository.find_by(id: user_id) || raise(UserNotFoundError, "User #{user_id} not found")
end
```

#### Go

- Follow Effective Go guidelines
- Use camelCase for unexported, PascalCase for exported identifiers
- Return errors explicitly (not exceptions)
- Use defer for cleanup operations
- Keep interfaces small and focused
- Document exported functions with comments
- Use Go's built-in formatting (`gofmt`)

```go
// Good: Explicit error handling
func FindUserByID(userID string) (*User, error) {
    if userID == "" {
        return nil, errors.New("user ID cannot be empty")
    }

    user, err := userRepository.FindByID(userID)
    if err != nil {
        return nil, fmt.Errorf("failed to find user: %w", err)
    }

    return user, nil
}
```

#### C#

- Follow Microsoft's C# Coding Conventions
- Use PascalCase for public members, camelCase for private
- Implement proper exception handling with specific exception types
- Use nullable reference types (C# 8.0+)
- Leverage LINQ for collection operations
- Document with XML comments
- Use async/await for asynchronous operations

```csharp
// Good: Nullable types and async operations
public async Task<User?> FindUserByIdAsync(string userId)
{
    if (string.IsNullOrWhiteSpace(userId))
    {
        throw new ArgumentException("User ID cannot be null or empty", nameof(userId));
    }

    return await _userRepository.FindByIdAsync(userId);
}
```

## Security Best Practices

### Input Validation

- Validate all user inputs at entry points
- Use parameterized queries to prevent SQL injection
- Sanitize data before rendering in views (XSS prevention)
- Implement proper authentication and authorization
- Never trust client-side validation alone

### Secrets Management

- Never commit secrets, API keys, or passwords to version control
- Use environment variables or secret management services
- Rotate credentials regularly
- Use different credentials for different environments
- Implement least privilege access principles

### Language-Specific Security

#### Java

- Use PreparedStatement for database queries
- Validate and sanitize inputs with Bean Validation
- Use OWASP Java Encoder for output encoding
- Implement proper session management

#### TypeScript/Node.js

- Use parameterized queries with ORMs (Sequelize, TypeORM)
- Sanitize inputs with libraries like `validator.js`
- Use helmet.js for Express security headers
- Implement rate limiting for APIs

#### Python

- Use parameterized queries with DB-API or ORMs (SQLAlchemy, Django ORM)
- Validate inputs with libraries like `marshmallow` or `pydantic`
- Use `secrets` module for generating secure tokens
- Implement CSRF protection in web frameworks

#### Ruby

- Use ActiveRecord with parameterized queries
- Implement strong parameters in Rails
- Use `bcrypt` for password hashing
- Enable CSRF protection in Rails

## File Management

### Directory Structure

- Maintain clean, logical directory structures
- Follow framework conventions (Maven Standard Directory Layout, Python package structure, etc.)
- Use consistent naming conventions across the project
- Avoid temporary or backup files in version control
- Organize code by feature or domain

### Language-Specific Structures

#### Java (Maven)

```
src/
  main/
    java/
      com/company/project/
    resources/
  test/
    java/
    resources/
pom.xml
```

#### TypeScript/Node.js

```
src/
  controllers/
  services/
  models/
  utils/
tests/
package.json
tsconfig.json
```

#### Python

```
project_name/
  __init__.py
  module1/
  module2/
tests/
setup.py or pyproject.toml
requirements.txt
```

#### Ruby (Rails)

```
app/
  controllers/
  models/
  views/
config/
lib/
spec/
Gemfile
```

## Testing Standards

### General Principles

- Write tests for new functionality
- Maintain test coverage above 80%
- Follow the testing pyramid (unit > integration > e2e)
- Use meaningful test names that describe behavior
- Keep tests independent and isolated
- Mock external dependencies appropriately

### Language-Specific Testing

#### Java

- Use JUnit 5 for unit tests
- Use Mockito or EasyMock for mocking
- Use AssertJ for fluent assertions
- Run tests with Maven Surefire or Gradle Test

#### TypeScript/Node.js

- Use Jest, Mocha, or Vitest for testing
- Use Supertest for API testing
- Implement both unit and integration tests
- Use test coverage tools (Istanbul, c8)

#### Python

- Use pytest or unittest for testing
- Use pytest-cov for coverage reporting
- Mock with unittest.mock or pytest fixtures
- Use tox for testing across Python versions

#### Ruby

- Use RSpec or Minitest for testing
- Use FactoryBot for test data
- Implement request and feature specs in Rails
- Use SimpleCov for coverage reporting

#### Go

- Use built-in testing package
- Use testify for assertions
- Implement table-driven tests
- Use gomock for mocking

#### C#

- Use xUnit, NUnit, or MSTest
- Use Moq for mocking
- Use FluentAssertions for readable assertions
- Run tests with dotnet test

## Documentation Standards

### Code Documentation

- Maintain single comprehensive README covering all aspects
- Reference official sources through MCP servers when available
- Update documentation when upgrading dependencies
- Keep documentation close to relevant code
- Use inline comments for complex business logic

### Language-Specific Documentation

#### Java

- Use Javadoc for public APIs
- Generate HTML documentation with `mvn javadoc:javadoc`
- Document parameters, return values, and exceptions

#### TypeScript

- Use JSDoc or TSDoc comments
- Generate documentation with TypeDoc
- Document interfaces and types

#### Python

- Use docstrings (PEP 257)
- Generate documentation with Sphinx
- Follow Google, NumPy, or reStructuredText style

#### Ruby

- Use YARD for documentation
- Generate docs with `yard doc`
- Use YARD tags for parameters and returns

#### Go

- Use godoc comments
- View documentation with `go doc`
- Document exported types and functions

#### C#

- Use XML documentation comments
- Generate docs with DocFX or Sandcastle
- Document public APIs thoroughly

## Version Control Standards

### Commit Practices

- Commit frequently with meaningful messages
- Follow conventional commits format
- Use feature branches for development
- Keep main/master branch deployable
- Tag releases appropriately
- Use .gitignore to exclude generated files and secrets

### Branch Strategy

- Use Git Flow, GitHub Flow, or trunk-based development
- Create feature branches from main/develop
- Use pull requests for code review
- Squash commits when merging if appropriate
- Delete merged branches

### Commit Message Format

```
<type>(<scope>): <subject>

<body>

<footer>
```

Types: feat, fix, docs, style, refactor, test, chore

## Continuous Integration/Continuous Deployment

### CI/CD Principles

- Automate builds and tests
- Run linting and formatting checks
- Perform security scans
- Generate code coverage reports
- Automate deployments to staging/production

### Language-Specific CI/CD

#### Java

- Build with Maven or Gradle
- Run tests in CI pipeline
- Use SonarQube for code quality
- Deploy artifacts to Nexus or Artifactory

#### TypeScript/Node.js

- Run `npm ci` for consistent builds
- Execute tests and linting
- Build production bundles
- Deploy to cloud platforms or registries

#### Python

- Set up virtual environment
- Install dependencies with pip
- Run pytest and coverage
- Deploy to PyPI or cloud services

#### Ruby

- Install gems with Bundler
- Run RSpec tests
- Check code with RuboCop
- Deploy with Capistrano or cloud services

## Code Review Checklist

- [ ] Code follows language-specific style guides
- [ ] Tests are included and passing
- [ ] Documentation is updated
- [ ] No secrets or sensitive data in code
- [ ] Error handling is implemented properly
- [ ] Code is readable and maintainable
- [ ] Dependencies are justified and documented
- [ ] Security best practices are followed
- [ ] Performance implications are considered
- [ ] Backward compatibility is maintained

## Quality Assurance

### Static Analysis

- **Java**: Use SpotBugs, PMD, Checkstyle
- **TypeScript**: Use ESLint, TSLint (deprecated)
- **Python**: Use pylint, flake8, mypy
- **Ruby**: Use RuboCop, Reek
- **Go**: Use golint, staticcheck, go vet
- **C#**: Use StyleCop, FxCop Analyzers

### Formatting Tools

- **Java**: Use google-java-format or Prettier
- **TypeScript**: Use Prettier or ESLint
- **Python**: Use black, autopep8, or yapf
- **Ruby**: Use RuboCop with auto-correct
- **Go**: Use gofmt or goimports
- **C#**: Use dotnet format

### Code Coverage Targets

- Maintain minimum 80% code coverage
- Prioritize critical business logic
- Use coverage tools specific to your language
- Track coverage trends over time
- Don't sacrifice quality for coverage numbers

## Classification

```yaml
category: development-standard
tags:
    - code-quality
    - workflow-automation
description: "Comprehensive development standards covering dependency management, code quality, security, file management, testing, documentation, version control, CI/CD, and code review practices across multiple programming languages (Java, TypeScript, Python, Ruby, Go, C#)."
```
