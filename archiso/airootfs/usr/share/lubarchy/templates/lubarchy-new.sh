#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

usage() {
    cat <<'EOF'
Usage: lubarchy-new.sh <rust|nestjs|next|dotnet|theme> <name> [--output-dir <dir>] [--dry-run] [--offline]

Templates:
  rust     Standalone Rust binary crate (always offline)
  nestjs   NestJS project with Lubarchy config overlay
  next     Next.js project with Lubarchy config overlay
  dotnet   C# .NET Web API project with Lubarchy config overlay
  theme    Lubarchy theme module (colors.toml + theme.json)

Flags:
  --output-dir <dir>   Parent directory for generated output
                       (default: "." for projects, "$HOME/.config/lubarchy/themes" for theme)
  --dry-run            Validate inputs and print actions without writing files
  --offline            Scaffold from local templates only (skip mise/npx/dotnet)
  -h, --help           Show this help message
EOF
}

validate_name() {
    local kind="$1"
    local value="$2"

    if [[ ! "$value" =~ ^[a-zA-Z0-9][a-zA-Z0-9._-]*$ ]]; then
        echo "Error: invalid name '$value'. Must match ^[a-zA-Z0-9][a-zA-Z0-9._-]*$" >&2
        exit 1
    fi

    if [[ "$value" == *".."* ]]; then
        echo "Error: invalid name '$value'. Must not contain '..'." >&2
        exit 1
    fi

    if [[ "$kind" == "theme" && "$value" == "active" ]]; then
        echo "Error: invalid theme name 'active' (reserved)." >&2
        exit 1
    fi
}

render_template_dir() {
    local src_dir="$1"
    local dst_dir="$2"
    local cargo_name="${NAME//./-}"
    local dotnet_ns="${NAME//./_}"
    dotnet_ns="${dotnet_ns//-/_}"
    if [[ "$dotnet_ns" =~ ^[0-9] ]]; then
        dotnet_ns="_${dotnet_ns}"
    fi

    if [[ ! -d "$src_dir" ]]; then
        echo "Error: template directory not found: $src_dir" >&2
        exit 1
    fi

    while IFS= read -r -d '' src_file; do
        local rel_path="${src_file#"$src_dir"/}"
        local dst_file="$dst_dir/$rel_path"

        if [[ "$DRY_RUN" == true ]]; then
            echo "[dry-run] write $dst_file"
            continue
        fi

        mkdir -p "$(dirname "$dst_file")"
        sed \
            -e "s|__PROJECT_NAME__|$NAME|g" \
            -e "s|__CARGO_NAME__|$cargo_name|g" \
            -e "s|__DOTNET_NAMESPACE__|$dotnet_ns|g" \
            "$src_file" > "$dst_file"
    done < <(find "$src_dir" -type f -print0 | sort -z)
}

run_or_print() {
    if [[ "$DRY_RUN" == true ]]; then
        echo "[dry-run] run: $*"
        return 0
    fi
    "$@"
}

if [[ $# -eq 0 ]]; then
    usage >&2
    exit 1
fi

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
    usage
    exit 0
fi

TYPE=""
NAME=""
OUTPUT_DIR=""
DRY_RUN=false
OFFLINE=false

while [[ $# -gt 0 ]]; do
    case "$1" in
        -h|--help)
            usage
            exit 0
            ;;
        --output-dir)
            if [[ $# -lt 2 || -z "$2" ]]; then
                echo "Error: --output-dir requires a directory argument." >&2
                exit 1
            fi
            OUTPUT_DIR="$2"
            shift 2
            ;;
        --output-dir=*)
            OUTPUT_DIR="${1#--output-dir=}"
            if [[ -z "$OUTPUT_DIR" ]]; then
                echo "Error: --output-dir requires a non-empty directory argument." >&2
                exit 1
            fi
            shift
            ;;
        --dry-run)
            DRY_RUN=true
            shift
            ;;
        --offline)
            OFFLINE=true
            shift
            ;;
        --)
            shift
            while [[ $# -gt 0 ]]; do
                if [[ -z "$TYPE" ]]; then
                    TYPE="$1"
                elif [[ -z "$NAME" ]]; then
                    NAME="$1"
                else
                    echo "Error: unexpected argument '$1'." >&2
                    usage >&2
                    exit 1
                fi
                shift
            done
            ;;
        -*)
            echo "Error: unknown flag '$1'." >&2
            usage >&2
            exit 1
            ;;
        *)
            if [[ -z "$TYPE" ]]; then
                TYPE="$1"
            elif [[ -z "$NAME" ]]; then
                NAME="$1"
            else
                echo "Error: unexpected argument '$1'." >&2
                usage >&2
                exit 1
            fi
            shift
            ;;
    esac
done

if [[ -z "$TYPE" || -z "$NAME" ]]; then
    usage >&2
    exit 1
fi

case "$TYPE" in
    rust|nestjs|next|dotnet|theme)
        ;;
    *)
        echo "Error: unknown template type '$TYPE'. Available: rust | nestjs | next | dotnet | theme" >&2
        exit 1
        ;;
esac

validate_name "$TYPE" "$NAME"

if [[ -z "$OUTPUT_DIR" ]]; then
    if [[ "$TYPE" == "theme" ]]; then
        OUTPUT_DIR="$HOME/.config/lubarchy/themes"
    else
        OUTPUT_DIR="."
    fi
fi

TARGET_DIR="${OUTPUT_DIR%/}/$NAME"
TEMPLATE_DIR="$SCRIPT_DIR/$TYPE"

if [[ -e "$TARGET_DIR" ]]; then
    if [[ -d "$TARGET_DIR" && -n "$(ls -A "$TARGET_DIR" 2>/dev/null || true)" ]]; then
        echo "Error: target directory '$TARGET_DIR' already exists and is not empty." >&2
        exit 1
    elif [[ ! -d "$TARGET_DIR" ]]; then
        echo "Error: target path '$TARGET_DIR' already exists and is not a directory." >&2
        exit 1
    fi
fi

if [[ "$DRY_RUN" == true ]]; then
    echo "[dry-run] template=$TYPE name=$NAME target=$TARGET_DIR offline=$OFFLINE"
else
    echo "[Lubarchy] Creating $TYPE template '$NAME' in $TARGET_DIR"
fi

case "$TYPE" in
    rust|theme)
        render_template_dir "$TEMPLATE_DIR" "$TARGET_DIR"
        ;;

    nestjs)
        if [[ "$OFFLINE" == false ]]; then
            if command -v mise >/dev/null 2>&1; then
                if [[ "$DRY_RUN" == true ]]; then
                    echo "[dry-run] run (in $OUTPUT_DIR): mise exec node -- npx -y @nestjs/cli new $NAME --package-manager pnpm --skip-git"
                else
                    mkdir -p "$OUTPUT_DIR"
                    (cd "$OUTPUT_DIR" && mise exec node -- npx -y @nestjs/cli new "$NAME" --package-manager pnpm --skip-git)
                fi
            else
                echo "[Lubarchy] Warning: 'mise' not found; applying offline NestJS overlays only." >&2
            fi
        fi
        render_template_dir "$TEMPLATE_DIR" "$TARGET_DIR"
        ;;

    next)
        if [[ "$OFFLINE" == false ]]; then
            if command -v mise >/dev/null 2>&1; then
                if [[ "$DRY_RUN" == true ]]; then
                    echo "[dry-run] run (in $OUTPUT_DIR): mise exec node -- npx -y create-next-app@latest $NAME --ts --tailwind --app --src-dir --use-pnpm"
                else
                    mkdir -p "$OUTPUT_DIR"
                    (cd "$OUTPUT_DIR" && mise exec node -- npx -y create-next-app@latest "$NAME" --ts --tailwind --app --src-dir --use-pnpm)
                fi
            else
                echo "[Lubarchy] Warning: 'mise' not found; applying offline Next.js overlays only." >&2
            fi
        fi
        render_template_dir "$TEMPLATE_DIR" "$TARGET_DIR"
        ;;

    dotnet)
        if [[ "$OFFLINE" == false ]]; then
            if command -v mise >/dev/null 2>&1; then
                if [[ "$DRY_RUN" == false ]]; then
                    mkdir -p "$OUTPUT_DIR"
                fi
                run_or_print mise exec dotnet -- dotnet new webapi -n "$NAME" -o "$TARGET_DIR"
            else
                echo "[Lubarchy] Warning: 'mise' not found; applying offline .NET overlays only." >&2
            fi
        fi
        render_template_dir "$TEMPLATE_DIR" "$TARGET_DIR"
        ;;
esac

if [[ "$DRY_RUN" == true ]]; then
    echo "[dry-run] Complete (no files written)."
else
    echo "[Lubarchy] '$NAME' ($TYPE) ready at $TARGET_DIR."
fi
