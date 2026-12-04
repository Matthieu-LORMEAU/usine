# Development environment: everything the project and its checks need. Started by
# `docker compose run --rm dev` (any editor) or by editors that support dev containers.
FROM node:26-trixie-slim AS node

FROM mcr.microsoft.com/devcontainers/base:trixie
# jq for the Claude Code hooks; Playwright's system libraries come further down.
RUN apt-get update && apt-get install -y --no-install-recommends \
      jq build-essential pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY --from=node /usr/local/bin/node /usr/local/bin/
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx

ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH PLAYWRIGHT_BROWSERS_PATH=/ms-playwright
# Rust: keep in step with backend/rust-toolchain.toml (that file decides; this only pre-installs).
# Check tools: the versions in tool-versions, which CI installs too.
COPY tool-versions /tmp/
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path \
      --profile minimal --default-toolchain 1.100 -c rustfmt,clippy,llvm-tools-preview \
    && curl -L --proto '=https' --tlsv1.2 -sSf \
      https://raw.githubusercontent.com/cargo-bins/cargo-binstall/v1.29.0/install-from-binstall-release.sh | bash \
    && cargo binstall -y --locked $(grep -vE '^(#|squawk-cli@)' /tmp/tool-versions) \
    && rm -rf $CARGO_HOME/registry \
    && chmod -R a+rwX $RUSTUP_HOME $CARGO_HOME # writable whatever user id vscode gets

RUN npm install -g "$(grep '^squawk-cli@' /tmp/tool-versions)" @anthropic-ai/claude-code \
    && npm cache clean --force

# Playwright's browser + system libraries, at the version in e2e/package-lock.json.
COPY --from=e2e package.json package-lock.json /tmp/e2e/
RUN cd /tmp/e2e && npm ci --no-audit --no-fund && npx playwright install --with-deps chromium \
    && chmod -R a+rX /ms-playwright && cd / && rm -rf /tmp/e2e /root/.npm

# The project folder belongs to your user on the host, not to the container user.
RUN git config --system safe.directory /workspace

# Starts as root (user id, volumes), then continues as vscode.
COPY start.sh /usr/local/bin/dev-start
WORKDIR /workspace
ENTRYPOINT ["bash", "/usr/local/bin/dev-start"]
CMD ["bash"]
