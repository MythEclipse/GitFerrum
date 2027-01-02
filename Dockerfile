# syntax=docker/dockerfile:1
# GitFerrum runtime image: single stage, alpine:3.21, and NO compile step.
#
# The binaries are built once in release.yml as static musl targets
# (x86_64-unknown-linux-musl / aarch64-unknown-linux-musl) and staged into the
# build context as:
#
#   amd64/GitFerrum      arm64/GitFerrum
#   public/              resources/views/      database/migrations/      deploy/
#
# buildx sets TARGETARCH per platform, so the same Dockerfile produces both
# linux/amd64 and linux/arm64 without QEMU-emulated Rust builds.
#
# Building this image from a source checkout is not supported: run
# `cargo build --release --target x86_64-unknown-linux-musl` (or the arm64
# target) and stage the result as above first. release.yml does exactly that.
ARG APP_VERSION=unknown

FROM alpine:3.21

ARG APP_VERSION
ARG TARGETARCH

LABEL org.opencontainers.image.title="GitFerrum" \
      org.opencontainers.image.description="Self-hosted Git forge (repositories, issues, pull requests, registry, packages)" \
      org.opencontainers.image.version="${APP_VERSION}" \
      org.opencontainers.image.licenses="MIT"

# ca-certificates is required, not cosmetic: the binary talks to PostgreSQL over
# TLS, to S3-compatible storage, to SMTP and to OAuth providers, and without a
# trust store every outbound TLS request fails. Keep the package set minimal:
# the runtime image lands around 95 MB (alpine base + the stripped musl binary,
# which is ~37 MB with opt-level=z / panic=abort), not the 50 MB a hello-world
# would fit in.
RUN apk add --no-cache ca-certificates \
    && addgroup -S -g 10001 gitferrum \
    && adduser -S -D -H -u 10001 -G gitferrum -h /app -s /sbin/nologin gitferrum

WORKDIR /app

COPY --chmod=0755 ${TARGETARCH}/GitFerrum /app/GitFerrum
COPY public /app/public
COPY resources /app/resources
COPY database /app/database
COPY deploy /app/deploy

# The framework resolves public/, resources/ and storage/ against APP_BASE_PATH,
# and reads .env from the working directory. Both are pinned here so a container
# started with an arbitrary WORKDIR still finds its assets.
ENV APP_BASE_PATH=/app \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    GIT_STORAGE_PATH=/var/lib/gitferrum/repositories \
    LOG_CHANNEL=stderr

# Bare repositories, LFS objects and push locks live here; they must survive the
# container, so this is a volume and is owned by the service user.
RUN mkdir -p /var/lib/gitferrum/repositories \
    && chown -R gitferrum:gitferrum /var/lib/gitferrum \
    && chmod 0700 /var/lib/gitferrum/repositories

USER gitferrum
EXPOSE 8000
VOLUME ["/var/lib/gitferrum"]

# BusyBox wget ships with alpine, so the probe needs no extra package. /up is the
# framework health route (app.rs: .health("/up")); it answers without touching the
# database, so a 200 means the HTTP stack is serving.
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
    CMD wget -q -O /dev/null "http://127.0.0.1:${SERVER_PORT}/up" || exit 1

# Migrations are NOT run on start: with several replicas that races, and a failed
# migration should stop a deploy, not a crash-looping container. Run
#   docker run --rm <image> /app/GitFerrum migrate --force
# once per release, then start the service.
ENTRYPOINT ["/app/GitFerrum"]
CMD ["serve"]
