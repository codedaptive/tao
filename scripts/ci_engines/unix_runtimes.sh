# unix_runtimes.sh: the engines that run on a runtime (Dart on its SDK, fetched here; PMD and detekt on the workflow's
# Java, RuboCop on its Ruby, PHPStan on its PHP, the npm tools on its Node); ci_engines_unix.sh sources it. Reads the
# entry's os, arm, B, O and C.
# shellcheck shell=bash
# os and arm are set by the entry before it sources this file.
# shellcheck disable=SC2154
# The install_* steps are called by name from the entry's loop.
# shellcheck disable=SC2329

install_dart() {
  a="dartsdk-$(pick linux-x64 macos-arm64 macos-x64)-release.zip"
  get "dart-3.14.1-$a" "https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.1/sdk/$a" \
    && rm -rf "$O/dart-sdk" && unzip -o -q "$C/dart-3.14.1-$a" -d "$O" && ln -sf "$O/dart-sdk/bin/dart" "$B/dart"
}

install_pmd() {
  get pmd-dist-7.29.0-bin.zip "$(gh_url pmd/pmd pmd_releases%2F7.29.0 pmd-dist-7.29.0-bin.zip)" \
    && rm -rf "$O/pmd-bin-7.29.0" && unzip -o -q "$C/pmd-dist-7.29.0-bin.zip" -d "$O" \
    && wrap pmd "$O/pmd-bin-7.29.0/bin/pmd"
}

install_detekt() {
  get detekt-cli-1.23.8.zip "$(gh_url detekt/detekt v1.23.8 detekt-cli-1.23.8.zip)" \
    && rm -rf "$O/detekt-cli-1.23.8" && unzip -o -q "$C/detekt-cli-1.23.8.zip" -d "$O" \
    && wrap detekt "$O/detekt-cli-1.23.8/bin/detekt-cli"
}

install_rubocop() {
  gem install --no-document rubocop -v 1.92.3 && ln -sf "$(ruby -e 'print Gem.bindir')/rubocop" "$B/rubocop"
}

install_phpstan() {
  get phpstan-2.3.7.phar "$(gh_url phpstan/phpstan 2.3.7 phpstan.phar)" \
    && install -m 755 "$C/phpstan-2.3.7.phar" "$B/phpstan"
}

# With the packages the engines crate's tests configure the engines with (typescript-eslint,
# stylelint-config-standard). On macOS they go under Homebrew's prefix, the folder those tests name.
install_npm_tools() {
  prefix=$(npm prefix -g)
  [ "$os" = mac ] && prefix=$(brew --prefix)
  npm install -g --prefix "$prefix" eslint@10.15.0 stylelint@18.1.0 markdownlint-cli2@0.24.2 typescript@7.0.2 \
    typescript-eslint@8.73.0 stylelint-config-standard@41.1.0 || return 1
  bin="$prefix/bin"
  for t in eslint stylelint markdownlint-cli2; do ln -sf "$bin/$t" "$B/$t" || return 1; done
  ln -sf "$(command -v node)" "$B/node" && ln -sf "$(command -v npm)" "$B/npm"
}
