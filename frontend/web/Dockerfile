FROM node:22-alpine AS deps

WORKDIR /app

# Copy lockfile (if present) and package.json for deterministic installs
COPY package.json package-lock.json* ./
RUN npm ci --ignore-scripts 2>/dev/null || npm install

# ---- build stage (needs devDependencies for nuxt build) ----
FROM deps AS build

WORKDIR /app
COPY . .
RUN npm run build

# ---- production runtime ----
FROM node:22-alpine AS runtime

WORKDIR /app

ENV NODE_ENV=production
ENV NITRO_PORT=3000
ENV NITRO_HOST=0.0.0.0

COPY --from=build /app/.output ./.output

HEALTHCHECK --interval=15s --timeout=3s --start-period=10s --retries=3 \
  CMD wget -qO- http://localhost:3000/ || exit 1

EXPOSE 3000

CMD ["node", ".output/server/index.mjs"]
