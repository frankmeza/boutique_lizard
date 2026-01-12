# Boutique Lizard - Backend

Rust backend for the Boutique Lizard POS system.

## Prerequisites

- Rust 1.88+
- PostgreSQL 16
- Diesel CLI (`cargo install diesel_cli --no-default-features --features postgres`)

## Database Setup

### Databases

The project uses two PostgreSQL databases:

| Database | Purpose |
|----------|---------|
| `boutique_lizard` | Development |
| `boutique_lizard_test` | Testing |

Each database contains:
- `users` - Main user data
- `seed_users` - Seed/test user data

### Option 1: Automated Setup (Recommended)

**Start PostgreSQL with Docker:**
```bash
docker run -d \
  --name boutique_postgres \
  -e POSTGRES_USER=postgres \
  -e POSTGRES_PASSWORD=postgres \
  -p 5432:5432 \
  postgres:16-alpine
```

**Run the setup script:**
```bash
./scripts/setup_databases.sh
```

This creates both databases, the user, and runs all migrations.

### Option 2: Manual Setup

**1. Start PostgreSQL:**
```bash
docker run -d \
  --name boutique_postgres \
  -e POSTGRES_USER=boutique_user \
  -e POSTGRES_PASSWORD=boutique_password \
  -e POSTGRES_DB=boutique_lizard \
  -p 5432:5432 \
  postgres:16-alpine
```

**2. Create the test database:**
```bash
docker exec -it boutique_postgres psql -U boutique_user -c "CREATE DATABASE boutique_lizard_test;"
```

**3. Configure environment:**
```bash
cp .env.example .env
```

**4. Run migrations on both databases:**
```bash
# Development database
diesel migration run

# Test database
DATABASE_URL=postgres://boutique_user:boutique_password@localhost:5432/boutique_lizard_test diesel migration run
```

## Running the Server

```bash
cargo run
```

Server runs at http://127.0.0.1:8080

## Running Tests

Tests run against the `boutique_lizard_test` database using `TEST_DATABASE_URL`:

```bash
cargo test
```

The test utilities in `src/test_db.rs` provide:
- `create_test_pool()` - Connection pool to test database
- `create_test_connection()` - Direct connection
- `run_test()` - Run tests in a transaction that rolls back

## Seeding Test Data

### Option 1: Rust binary (recommended)
```bash
cargo run --bin seed
```

### Option 2: SQL file
```bash
psql $DATABASE_URL -f seeds/users.sql
```

### Test Users

| Email               | Password    |
|---------------------|-------------|
| alice@example.com   | password123 |
| bob@example.com     | password123 |
| charlie@example.com | password123 |

## API Endpoints

### Health Check
- `GET /health` - Returns "OK COOL"

### Users
- `GET /api/v1/users` - List all users
- `POST /api/v1/users` - Create a user
- `GET /api/v1/users/:id` - Get a user by ID
- `PUT /api/v1/users/:id` - Update a user
- `DELETE /api/v1/users/:id` - Delete a user

### Example Requests

**Create user:**
```bash
curl -X POST http://127.0.0.1:8080/api/v1/users \
  -H "Content-Type: application/json" \
  -d '{"email": "test@example.com", "password": "mypassword"}'
```

**List users:**
```bash
curl http://127.0.0.1:8080/api/v1/users
```

**Get user:**
```bash
curl http://127.0.0.1:8080/api/v1/users/<uuid>
```

**Update user:**
```bash
curl -X PUT http://127.0.0.1:8080/api/v1/users/<uuid> \
  -H "Content-Type: application/json" \
  -d '{"email": "newemail@example.com"}'
```

**Delete user:**
```bash
curl -X DELETE http://127.0.0.1:8080/api/v1/users/<uuid>
```

## Project Structure

```
backend/
├── src/
│   ├── main.rs           # Server entry point
│   ├── lib.rs            # Library exports
│   ├── db.rs             # Database connection pool
│   ├── error.rs          # Error types
│   ├── schema.rs         # Diesel schema
│   ├── test_db.rs        # Test database utilities
│   ├── bin/
│   │   └── seed.rs       # Database seeder
│   └── users/
│       ├── mod.rs
│       ├── models.rs     # User structs
│       ├── handlers/     # HTTP handlers
│       └── db/           # Database operations
├── migrations/           # Diesel migrations
├── seeds/                # SQL seed files
├── scripts/              # Setup scripts
├── Cargo.toml
├── diesel.toml
├── .env.example
└── .env
```
