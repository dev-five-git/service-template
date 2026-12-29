#!/usr/bin/env bash
# Builds what the deployment builds, starts it, and asks every part for a page.
# Usage: scripts/check-image.sh [port]
set -euo pipefail
cd "$(dirname "$0")/.."

port=${1:-8088}
dir=$(mktemp -d)
name=check-image-$$
compose() { docker compose --project-name "$name" --project-directory "$dir" "$@"; }
finish() {
  status=$?
  [ $status = 0 ] || compose logs --tail 40 || true
  compose down --rmi local --volumes > /dev/null 2>&1 || true
  docker rm -f "$name" > /dev/null 2>&1 || true
  docker rmi "$name" > /dev/null 2>&1 || true
  rm -rf "$dir"
  exit $status
}
trap finish EXIT

docker build -f Dockerfile.build -t "$name" .
docker create --name "$name" "$name" true > /dev/null
for part in front api admin; do docker cp "$name:/app/$part.tar.gz" "$dir/"; done
cp docker-compose.yml nginx.conf Dockerfile.front Dockerfile.api Dockerfile.admin "$dir/"

key=$(od -An -N24 -tx1 /dev/urandom | tr -d ' \n')
mkdir -p "$dir/apis/api" "$dir/apps/admin"
echo "ADMIN_API_KEY=$key" > "$dir/apis/api/.env"
printf 'ADMIN_API_KEY=%s\nJWT_SECRET=%s\nYEOLLIN_ADMIN_USERNAME=admin\nYEOLLIN_ADMIN_PASSWORD=%s\n' "$key" "$key" "$key" > "$dir/apps/admin/.env"

PORT=127.0.0.1:$port compose up --detach --build --wait

ask() { curl --silent --show-error --max-time 20 -H "Host: $1.example.com" "${@:3}" "http://127.0.0.1:$port$2"; }
expect() {
  answer=$(ask "$1" "$2" --output /dev/null --write-out '%{http_code}')
  echo "$1 $2: $answer"
  [ "$answer" = "$3" ] || { echo "expected $3"; exit 1; }
}
expect www / 200
expect api /health 200
# Only the plugins of the admin may ask, from inside.
expect api /admin/status 404
expect admin /signin 200
expect admin /api/example 401

token=$(ask admin /api/auth/login -H 'Content-Type: application/json' --data "{\"username\":\"admin\",\"password\":\"$key\"}" | sed -n 's/.*"access_token":"\([^"]*\)".*/\1/p')
status=$(ask admin /api/example -H "Authorization: Bearer $token")
echo "admin to api: $status"
[ "$status" = '{"connection":"working","database":true}' ]

# The admin goes back to a backup and starts again by itself. Docker must not notice.
backup() { ask admin "/api/backup$1" -H "Authorization: Bearer $token" "${@:2}"; }
# until_has <text> <command...>
until_has() {
  for _ in $(seq 60); do
    answer=$("${@:2}" || true)
    case $answer in *"$1"*) return ;; esac
    sleep 1
  done
  echo "no $1 in: ${answer:0:300}"
  exit 1
}
started() { docker inspect --format '{{.State.StartedAt}} {{.RestartCount}}' "$(compose ps --quiet admin)"; }
site() { ask admin /api/site/public; }

since=$(started)
backup '' --request POST > /dev/null
until_has '"id":"' backup ''
id=$(echo "$answer" | sed -n 's/.*"backups":\[{[^}]*"id":"\([^"]*\)".*/\1/p')
ask admin /api/site/settings --request PATCH -H "Authorization: Bearer $token" -H 'Content-Type: application/json' --data '{"name":"After the backup"}' > /dev/null
until_has '"name":"After the backup"' site
until_has '"state":"ready"' backup "/restores/$id/check" --request POST
backup "/restores/$id" --request POST > /dev/null
until_has '"name":""' site
[ "$(started)" = "$since" ] || { echo "the container has started again"; exit 1; }
echo "admin: back to its backup"
