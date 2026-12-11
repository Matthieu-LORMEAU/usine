# ---- Angular frontend: build with Node LTS, serve with unprivileged nginx ----
FROM node:26-alpine AS build
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npx ng build --configuration production

FROM nginxinc/nginx-unprivileged:stable-alpine
# The image's entrypoint writes conf.d/default.conf from the template, with the DNS server it
# finds and BACKEND_URL: set it to run the image elsewhere than this compose stack.
COPY nginx.conf.template /etc/nginx/templates/default.conf.template
ENV NGINX_ENTRYPOINT_LOCAL_RESOLVERS=1 BACKEND_URL=http://backend:8080
COPY security-headers.conf /etc/nginx/snippets/security-headers.conf
COPY --from=build /app/dist/frontend/browser /usr/share/nginx/html
EXPOSE 8080
HEALTHCHECK --interval=10s --timeout=3s --retries=3 CMD wget -q -O /dev/null http://127.0.0.1:8080/ || exit 1
