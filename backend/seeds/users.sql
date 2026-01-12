-- Seed data for users and seed_users tables
-- Passwords are all "password123" hashed with bcrypt (cost 12)

-- Seed the users table
INSERT INTO users (email, password_hash) VALUES
    ('alice@example.com', '$2b$12$LQv3c1yqBwE5d7wx8xLOu.JLhXEPfDz6C1rqpF3Qq8X3rGzQvVKjK'),
    ('bob@example.com', '$2b$12$LQv3c1yqBwE5d7wx8xLOu.JLhXEPfDz6C1rqpF3Qq8X3rGzQvVKjK'),
    ('charlie@example.com', '$2b$12$LQv3c1yqBwE5d7wx8xLOu.JLhXEPfDz6C1rqpF3Qq8X3rGzQvVKjK')
ON CONFLICT (email) DO NOTHING;

-- Seed the seed_users table
INSERT INTO seed_users (email, password_hash) VALUES
    ('alice@example.com', '$2b$12$LQv3c1yqBwE5d7wx8xLOu.JLhXEPfDz6C1rqpF3Qq8X3rGzQvVKjK'),
    ('bob@example.com', '$2b$12$LQv3c1yqBwE5d7wx8xLOu.JLhXEPfDz6C1rqpF3Qq8X3rGzQvVKjK'),
    ('charlie@example.com', '$2b$12$LQv3c1yqBwE5d7wx8xLOu.JLhXEPfDz6C1rqpF3Qq8X3rGzQvVKjK')
ON CONFLICT (email) DO NOTHING;
