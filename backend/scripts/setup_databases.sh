#!/bin/bash

# Setup script for boutique_lizard databases
# Creates both development and test databases

set -e

DB_USER="boutique_user"
DB_PASSWORD="boutique_password"
DB_HOST="localhost"
DB_PORT="5432"

echo "=== Boutique Lizard Database Setup ==="
echo ""

# Check if psql is available
if ! command -v psql &> /dev/null; then
    echo "Error: psql is not installed. Please install PostgreSQL first."
    exit 1
fi

# Create databases
echo "Creating databases..."

# Create development database
echo "  Creating boutique_lizard database..."
psql -h $DB_HOST -p $DB_PORT -U postgres -c "CREATE DATABASE boutique_lizard;" 2>/dev/null || echo "    (already exists)"

# Create test database
echo "  Creating boutique_lizard_test database..."
psql -h $DB_HOST -p $DB_PORT -U postgres -c "CREATE DATABASE boutique_lizard_test;" 2>/dev/null || echo "    (already exists)"

# Create user if not exists
echo "  Creating user $DB_USER..."
psql -h $DB_HOST -p $DB_PORT -U postgres -c "CREATE USER $DB_USER WITH PASSWORD '$DB_PASSWORD';" 2>/dev/null || echo "    (already exists)"

# Grant privileges
echo "  Granting privileges..."
psql -h $DB_HOST -p $DB_PORT -U postgres -c "GRANT ALL PRIVILEGES ON DATABASE boutique_lizard TO $DB_USER;"
psql -h $DB_HOST -p $DB_PORT -U postgres -c "GRANT ALL PRIVILEGES ON DATABASE boutique_lizard_test TO $DB_USER;"

# Grant schema privileges (needed for PostgreSQL 15+)
psql -h $DB_HOST -p $DB_PORT -U postgres -d boutique_lizard -c "GRANT ALL ON SCHEMA public TO $DB_USER;" 2>/dev/null || true
psql -h $DB_HOST -p $DB_PORT -U postgres -d boutique_lizard_test -c "GRANT ALL ON SCHEMA public TO $DB_USER;" 2>/dev/null || true

echo ""
echo "=== Running migrations ==="

# Run migrations on development database
echo "  Running migrations on boutique_lizard..."
DATABASE_URL="postgres://$DB_USER:$DB_PASSWORD@$DB_HOST:$DB_PORT/boutique_lizard" diesel migration run

# Run migrations on test database
echo "  Running migrations on boutique_lizard_test..."
DATABASE_URL="postgres://$DB_USER:$DB_PASSWORD@$DB_HOST:$DB_PORT/boutique_lizard_test" diesel migration run

echo ""
echo "=== Setup complete! ==="
echo ""
echo "Databases created:"
echo "  - boutique_lizard (development)"
echo "  - boutique_lizard_test (testing)"
echo ""
echo "To seed test data, run:"
echo "  cargo run --bin seed"
