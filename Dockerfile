# ---------- Builder: compile and generate ----------
FROM rust:1.87-bookworm AS builder

WORKDIR /app

# Copy the workspace and fetch locked dependencies
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY src ./src
RUN cargo fetch --locked

# Provide test fixtures needed by unit tests without copying full sites
COPY sites/test ./sites/test
COPY sites/polgarand.org/assets ./sites/polgarand.org/assets

# Run tests in single-threaded mode per repo rules
RUN cargo test --locked --workspace -- --test-threads=1

# Build release binary
RUN cargo build --locked --release

# Copy sites only after the binary is built for better caching
COPY sites ./sites

# Generate sites (outputs into ./out/<site_name>)
RUN ./target/release/my-static-websites generate polgarhivatal.nl \
 && ./target/release/my-static-websites generate polgarand.org


# ---------- Runtime: nginx to serve generated output ----------
FROM nginx:alpine AS runtime

# Replace default server config with two vhosts
COPY nginx/default.conf /etc/nginx/conf.d/default.conf

# Copy generated static sites
COPY --from=builder /app/out/polgarand.org /usr/share/nginx/html/polgarand.org
COPY --from=builder /app/out/polgarhivatal.nl /usr/share/nginx/html/polgarhivatal.nl

EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
