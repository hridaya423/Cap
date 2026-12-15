set -euo pipefail
base=6dda0f6e37ef664094d0d79c7ed156a3d9dabd85
blur=a5502435ce6970a906cb770f5c5734484a35ce88
picker=a9fcfd83d82487f03ec6d4ae2fc87490efb0298d
fetch() {
    curl -fsSL --retry 3 "https://raw.githubusercontent.com/hridaya423/Cap/$1/apps/desktop-gpui/kernels/src/$2.rs" -o "src/$3.rs"
}
fetch "$base" screenshot screenshot
fetch "$blur" screenshot blur
fetch "$base" thumbnail baseline
fetch "$picker" thumbnail thumbnail
sha256sum -c sources.sha256
if [[ $(uname -m) == x86_64 ]]; then
    for src in src/baseline.rs src/thumbnail.rs; do
        [[ $(grep -Fc 'if is_x86_feature_detected!("avx2") {' "$src") == 2 ]]
        sed -i 's/if is_x86_feature_detected!("avx2") {/if false {/' "$src"
    done
    echo "Forced the portable row accumulation and Lanczos passes in both thumbnail modules."
fi
