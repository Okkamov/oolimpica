#!/usr/bin/env bash
# Run all Oolimpica database migrations in dependency order.
#
# Usage:
#   ./infra/scripts/run-migrations.sh
#   DB_URL=postgres://user:pass@host:5432/db ./infra/scripts/run-migrations.sh
set -euo pipefail

DB_URL="${DB_URL:-postgres://oolimpica:oolimpica_dev@localhost:5432/oolimpica}"
MIGRATIONS_DIR="${MIGRATIONS_DIR:-backend/migrations}"

# Migration order respects foreign key dependencies:
#   1. auth (users - referenced by everything)
#   2. iam  (roles, policies - references users)
#   3. activity (definitions, instances - references users)
#   4. ir (bytecode - references activities)
#   5. tracking (sessions, points - references users, instances)
#   6. scoring (scores, leaderboards - references users, instances)
#   7. oracle (registrations, messages - references users, activities)
#   8. social (communities, groups - references users)
#   9. feed (feed items - references users)
#  10. forum (threads, posts - references users)
#  11. messaging (conversations, messages - references users)
#  12. media (assets - references users)
#  13. maps (routes, pois - references users)
#  14. moderation (reports - references users)
#  15. notification (notifications - references users)
#  16. support (tickets - references users)
#  17. audit (audit log - references users, standalone)

SCHEMAS=(
  auth
  iam
  activity
  ir
  tracking
  scoring
  oracle
  social
  feed
  forum
  messaging
  media
  maps
  moderation
  notification
  support
  audit
)

echo "=== Oolimpica Database Migration ==="
echo "Database: $DB_URL"
echo ""

for schema in "${SCHEMAS[@]}"; do
  schema_dir="$MIGRATIONS_DIR/$schema"
  if [ ! -d "$schema_dir" ]; then
    echo "SKIP  $schema (no migration directory)"
    continue
  fi

  for sql_file in "$schema_dir"/*.sql; do
    if [ ! -f "$sql_file" ]; then
      continue
    fi
    echo -n "  APPLY $sql_file ... "
    if psql "$DB_URL" -q -f "$sql_file" 2>/dev/null; then
      echo "OK"
    else
      echo "FAIL (may already exist, continuing)"
    fi
  done
done

echo ""
echo "=== Migration complete ==="
