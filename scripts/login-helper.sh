#!/usr/bin/env bash
set -euo pipefail
BASE="${BASE:-http://localhost:8080}"
EMAIL="${1:-admin@example.com}"
PASSWORD="${2:-Password123!}"
echo "Start login for $EMAIL"
curl -sS -X POST "$BASE/auth/login" -H 'Content-Type: application/json' \
  -d "{\"email\":\"$EMAIL\",\"password\":\"$PASSWORD\"}"
echo
echo "Retrieve the latest development email at: $BASE/dev/email-logs/latest"
