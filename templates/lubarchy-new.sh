#!/usr/bin/env bash
set -euo pipefail

TYPE="${1:-}"
NAME="${2:-}"

if [[ -z "$TYPE" || -z "$NAME" ]]; then
    echo "Usage: lubarchy-new <rust|nestjs|next|dotnet|theme> <project-name>"
    exit 1
fi

case "$TYPE" in
    rust)
        echo "[Lubarchy] Creating Rust project: $NAME"
        cargo new "$NAME"
        cat <<EOF > "$NAME/.env.example"
LUBARCHY_AI_PROVIDER=ollama
LUBARCHY_AI_URL=http://127.0.0.1:11434/v1
LUBARCHY_AI_MODEL=qwen2.5-coder
EOF
        ;;

    nestjs)
        echo "[Lubarchy] Creating NestJS project: $NAME"
        mise exec node -- npx -y @nestjs/cli new "$NAME" --package-manager pnpm --skip-git
        cat <<EOF > "$NAME/.env.example"
PORT=3000
LUBARCHY_CORE_URL=http://127.0.0.1:7777
LUBARCHY_AI_PROVIDER=ollama
EOF
        ;;

    next)
        echo "[Lubarchy] Creating Next.js project: $NAME"
        mise exec node -- npx -y create-next-app@latest "$NAME" --ts --tailwind --app --src-dir --use-pnpm
        cat <<EOF > "$NAME/.env.local.example"
NEXT_PUBLIC_LUBARCHY_CORE_URL=http://127.0.0.1:7777
EOF
        ;;

    dotnet)
        echo "[Lubarchy] Creating C# .NET Web API project: $NAME"
        mise exec dotnet -- dotnet new webapi -n "$NAME" -o "$NAME"
        cat <<EOF > "$NAME/appsettings.Lubarchy.json"
{
  "Lubarchy": {
    "CoreUrl": "http://127.0.0.1:7777",
    "AiProvider": "ollama"
  }
}
EOF
        ;;

    theme)
        echo "[Lubarchy] Creating Hyprland/Waybar theme module: $NAME"
        mkdir -p "$HOME/.config/lubarchy/themes/$NAME"
        cat <<EOF > "$HOME/.config/lubarchy/themes/$NAME/theme.json"
{
  "name": "$NAME",
  "hyprland": "hypr.conf",
  "waybar": "style.css",
  "colors": {
    "bg": "#0f172a",
    "accent": "#38bdf8"
  }
}
EOF
        ;;

    *)
        echo "Unknown template type: $TYPE"
        echo "Available: rust | nestjs | next | dotnet | theme"
        exit 1
        ;;
esac

echo "[Lubarchy] Project '$NAME' ($TYPE) ready."
