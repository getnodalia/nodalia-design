FROM python:3.12-slim
WORKDIR /app
ENV PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1
RUN mkdir /app/data && chown 10001:10001 /app/data && chmod 700 /app/data
COPY recovery.py pairing.py accounts.py billing.py server.py storage.py account.html style.css app.js ./
USER 10001:10001
EXPOSE 8787
HEALTHCHECK --interval=10s --timeout=4s CMD ["python","-c","import urllib.request; urllib.request.urlopen('http://127.0.0.1:8787/healthz',timeout=3).read()"]
ENTRYPOINT ["python","server.py"]
CMD ["serve","--bind","0.0.0.0"]
