# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

This is a full-stack point-of-sale system for a boutique imports shop.

## Tech Stack

### Backend
- **Language**: Rust
- **Web Framework**: Salvo.rs
- **Database**: PostgreSQL
- **ORM**: Diesel

### Frontend
- **Package Manager**: pnpm
- **Framework**: React
- **Language**: TypeScript
- **Build Tool**: Vite

## Development Commands

### Backend

```bash
cd backend

# Build
cargo build

# Run server (starts on http://127.0.0.1:8080)
cargo run

# Run tests
cargo test

# Check code without building
cargo check

# Format code
cargo fmt

# Lint
cargo clippy
```

### Frontend

```bash
cd frontend

# Install dependencies
pnpm install

# Start dev server (http://localhost:5173)
pnpm dev

# Build for production
pnpm build

# Preview production build
pnpm preview

# Lint
pnpm lint
```

### Database Migrations (Diesel)

```bash
cd backend

# Create a new migration
diesel migration generate <migration_name>

# Run pending migrations
diesel migration run

# Revert last migration
diesel migration revert

# Redo last migration (revert + run)
diesel migration redo
```

## PostgreSQL Local Setup

### Option 1: Using Docker (Recommended)

```bash
docker run -d \
  --name boutique_postgres \
  -e POSTGRES_USER=boutique_user \
  -e POSTGRES_PASSWORD=boutique_password \
  -e POSTGRES_DB=boutique_lizard \
  -p 5432:5432 \
  postgres:16-alpine
```

### Option 2: Using Homebrew (macOS)

```bash
# Install PostgreSQL
brew install postgresql@16

# Start PostgreSQL service
brew services start postgresql@16

# Create user and database
createuser -s boutique_user
psql -c "ALTER USER boutique_user PASSWORD 'boutique_password';"
createdb -O boutique_user boutique_lizard
```

### Initialize Diesel

After PostgreSQL is running:

```bash
cd backend

# Copy environment file
cp .env.example .env

# Initialize diesel (creates migrations directory and diesel.toml)
diesel setup

# Run migrations
diesel migration run
```

## API Endpoints

- `GET /health` - Health check, returns "OK COOL"

## Project Structure

```
boutique_lizard/
├── backend/
│   ├── src/
│   │   └── main.rs
│   ├── migrations/        # Diesel migrations (after diesel setup)
│   ├── Cargo.toml
│   ├── diesel.toml        # Diesel config (after diesel setup)
│   ├── .env.example
│   └── .env               # Local config (not committed)
└── frontend/
    ├── src/
    │   ├── App.tsx
    │   └── main.tsx
    ├── public/
    ├── package.json
    ├── tsconfig.json
    └── vite.config.ts
```
