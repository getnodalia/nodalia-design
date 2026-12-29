FROM python:3.12-slim
WORKDIR /app
ENV PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1
RUN mkdir /app/data && chown 10001:10001 /app/data && chmod 700 /app/data
ARG CLOUD_OAUTH=0
COPY requirements-oauth.txt ./
RUN if [ "$CLOUD_OAUTH" = "1" ]; then python -m pip install --no-cache-dir --only-binary=:all: -r requirements-oauth.txt; fi
COPY integrations.py providers.py integrations.js recovery.py pairing.py accounts.py billing.py server.py storage.py account.html style.css app.js ./
USER 10001:10001
EXPOSE 8787
HEALTHCHECK --interval=10s --timeout=4s CMD ["python","-c","import urllib.request; urllib.request.urlopen('http://127.0.0.1:8787/healthz',timeout=3).read()"]
ENTRYPOINT ["python","server.py"]
CMD ["serve","--bind","0.0.0.0"]
