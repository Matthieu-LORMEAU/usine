# pg_dump of the same major version as the server, plus age (encryption) and rclone (upload).
FROM postgres:19-alpine
RUN apk add --no-cache age rclone
COPY backup.sh /backup.sh
USER postgres
ENTRYPOINT ["/bin/sh", "/backup.sh"]
