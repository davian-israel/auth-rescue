FROM rust:1-slim AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY static ./static
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=build /app/target/release/auth-rescue /usr/local/bin/auth-rescue
ENV PORT=8080
EXPOSE 8080
CMD ["auth-rescue"]
