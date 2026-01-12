# Testing Users CRUD with cURL

**Prerequisites:** Server running at `http://127.0.0.1:8080`

```bash
cargo run
```

---

## 1. Create User (POST)

```bash
curl -X POST http://127.0.0.1:8080/api/v1/users \
  -H "Content-Type: application/json" \
  -d '{"email": "test@example.com", "password": "mypassword123"}'
```

**Response (201 Created):**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "test@example.com",
  "created_at": "2026-01-12T02:30:00",
  "updated_at": "2026-01-12T02:30:00"
}
```

---

## 2. List All Users (GET)

```bash
curl http://127.0.0.1:8080/api/v1/users
```

**Response (200 OK):**
```json
[
  {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "email": "test@example.com",
    "created_at": "2026-01-12T02:30:00",
    "updated_at": "2026-01-12T02:30:00"
  }
]
```

---

## 3. Get Single User (GET)

```bash
# Replace <UUID> with actual user ID from create response
curl http://127.0.0.1:8080/api/v1/users/<UUID>
```

**Example:**
```bash
curl http://127.0.0.1:8080/api/v1/users/550e8400-e29b-41d4-a716-446655440000
```

---

## 4. Update User (PUT)

**Update email only:**
```bash
curl -X PUT http://127.0.0.1:8080/api/v1/users/<UUID> \
  -H "Content-Type: application/json" \
  -d '{"email": "newemail@example.com"}'
```

**Update password only:**
```bash
curl -X PUT http://127.0.0.1:8080/api/v1/users/<UUID> \
  -H "Content-Type: application/json" \
  -d '{"password": "newpassword456"}'
```

**Update both:**
```bash
curl -X PUT http://127.0.0.1:8080/api/v1/users/<UUID> \
  -H "Content-Type: application/json" \
  -d '{"email": "updated@example.com", "password": "newpassword456"}'
```

---

## 5. Delete User (DELETE)

```bash
curl -X DELETE http://127.0.0.1:8080/api/v1/users/<UUID>
```

**Response (204 No Content):** Empty body on success

---

## Error Responses

| Status | Meaning |
|--------|---------|
| 400 | Bad request (invalid JSON, empty email/password) |
| 404 | User not found |
| 409 | Conflict (email already exists) |
| 500 | Server error |

**Example error:**
```json
{"error": "User not found"}
```

---

## Quick Test Script

```bash
#!/bin/bash

# Create user and capture ID
USER=$(curl -s -X POST http://127.0.0.1:8080/api/v1/users \
  -H "Content-Type: application/json" \
  -d '{"email": "quicktest@example.com", "password": "test123"}')
echo "Created: $USER"

ID=$(echo $USER | grep -o '"id":"[^"]*"' | cut -d'"' -f4)
echo "ID: $ID"

# Read
echo -e "\nGet user:"
curl -s http://127.0.0.1:8080/api/v1/users/$ID

# Update
echo -e "\n\nUpdate user:"
curl -s -X PUT http://127.0.0.1:8080/api/v1/users/$ID \
  -H "Content-Type: application/json" \
  -d '{"email": "updated@example.com"}'

# Delete
echo -e "\n\nDelete user:"
curl -s -X DELETE http://127.0.0.1:8080/api/v1/users/$ID -w "\nStatus: %{http_code}\n"

# Verify deleted
echo -e "\nVerify deleted:"
curl -s http://127.0.0.1:8080/api/v1/users/$ID
```
