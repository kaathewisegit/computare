set -e

check() {
	local flags="$1"
	echo "# ${flags}"

	cargo check --profile test --tests ${flags}
	cargo clippy --profile test --tests ${flags}
	cargo test --profile test --no-default-features ${flags}
}

case "$1" in
	"check")
		cargo fmt --check

		check ""
		check " --features libm"
		check " --features std"
		check " --features libm,std"
		check " --features rand"
		check " --features rand,std"
		;;
	"fuzz")
		if [ -n "$2" ]; then
			export ARBTEST_BUDGET_MS="$2"
		fi

		cargo test --profile profile
		;;
	"miri")
		MIRIFLAGS="-Zmiri-tree-borrows" cargo +nightly miri test --package computare-linalg -- "$2"
		;;
	*)
		echo "Usage: $0 {check|fuzz|miri}" >&2
		exit 1
		;;
esac
