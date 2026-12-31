# SPDX-License-Identifier: MIT
"""Fixed provider APIs. No user-defined URLs, redirects with credentials or background copies."""
import http.client
import json
import re
import secrets
from urllib.parse import quote, urlencode, urlsplit

from storage import Failure

GOOGLE = "https://www.googleapis.com/drive/v3/files"
DROPBOX = "https://api.dropboxapi.com/2/files/"
CONTENT = "https://content.dropboxapi.com/2/files/"
GRAPH = "https://graph.microsoft.com/v1.0/me/drive"
LIMIT = 64_000_000
PAGE = 50
PROVIDERS = {
    "google": ("https://accounts.google.com/o/oauth2/v2/auth", "https://oauth2.googleapis.com/token",
               "https://www.googleapis.com/auth/drive.file"),
    "dropbox": ("https://www.dropbox.com/oauth2/authorize", "https://api.dropboxapi.com/oauth2/token",
                "files.metadata.read files.content.read files.content.write"),
    "onedrive": ("https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
                 "https://login.microsoftonline.com/common/oauth2/v2.0/token",
                 "offline_access https://graph.microsoft.com/Files.ReadWrite.AppFolder"),
}


def request(url, token=None, *, method="GET", body=None, headers=None, raw=False, graph_redirect=False):
    """Only call with constants or API-generated values checked below."""
    url = urlsplit(url)
    if url.scheme != "https" or not url.hostname or url.netloc != url.hostname or url.fragment:
        raise Failure(502)
    headers = dict(headers or {})
    if token:
        headers["Authorization"] = "Bearer " + token
    conn = http.client.HTTPSConnection(url.hostname, timeout=25)
    try:
        conn.request(method, url.path + ("?" + url.query if url.query else ""), body, headers)
        res = conn.getresponse()
        if graph_redirect and res.status == 302:
            # Microsoft returns a temporary, preauthenticated URL. Never forward the bearer token.
            target = res.getheader("Location", "")
            host = urlsplit(target).hostname or ""
            if not host.endswith((".1drv.com", ".sharepoint.com", ".files.live.com", ".storage.live.com")):
                raise Failure(502)
            return request(target, raw=True)
        if res.status in (401, 403):
            raise Failure(424)
        if res.status in (404, 409, 412, 413, 429, 507):
            raise Failure(res.status)
        if not 200 <= res.status < 300:
            if res.status == 400 and not token:
                raise Failure(424)
            raise Failure(502)
        limit = LIMIT if raw else 2_000_000
        data = res.read(limit + 1)
        if len(data) > limit:
            raise Failure(413)
        if res.length:
            raise Failure(502)
        if raw:
            return data
        result = json.loads(data)
        if not isinstance(result, dict):
            raise Failure(502)
        return result
    except (OSError, http.client.HTTPException, ValueError, UnicodeError):
        raise Failure(502) from None
    finally:
        conn.close()


def exchange(provider, params):
    reply = request(PROVIDERS[provider][1], method="POST", body=urlencode(params).encode(),
                    headers={"Content-Type": "application/x-www-form-urlencoded"})
    if not isinstance(reply.get("access_token"), str) or not reply["access_token"]:
        raise Failure(424)
    return reply


def _dropbox(method, token, body):
    return request(DROPBOX + method, token, method="POST", body=json.dumps(body).encode(),
                   headers={"Content-Type": "application/json"})


def files(provider, token, cursor):
    """App-created or explicitly authorized documents only. No full-drive scope."""
    if provider == "google":
        args = {"q": "trashed = false", "orderBy": "modifiedTime desc", "pageSize": PAGE,
                "fields": "nextPageToken,files(id,name,size,mimeType,version)"}
        if cursor:
            args["pageToken"] = cursor
        result = request(GOOGLE + "?" + urlencode(args), token)
        rows = [f for f in result["files"] if not f["mimeType"].startswith("application/vnd.google-apps.")]
        next_page = result.get("nextPageToken")
    elif provider == "dropbox":
        result = (_dropbox("list_folder/continue", token, {"cursor": cursor}) if cursor else
                  _dropbox("list_folder", token, {"path": "", "limit": PAGE, "recursive": False}))
        rows = [f for f in result["entries"] if f[".tag"] == "file" and f.get("is_downloadable", True)]
        next_page = result["cursor"] if result["has_more"] else None
    else:
        url = GRAPH + "/special/approot/children?$select=id,name,size,file,eTag&$top=" + str(PAGE)
        if cursor:
            if not cursor.startswith("https://graph.microsoft.com/v1.0/"):
                raise Failure(502)
            url = cursor
        result = request(url, token)
        rows = [f for f in result["value"] if "file" in f]
        next_page = result.get("@odata.nextLink")
    entries = []
    for row in rows:
        key = row["id"]
        name = row["name"]
        if not isinstance(key, str) or not key or "/" in key or key in (".", ".."):
            raise Failure(502)
        if not isinstance(name, str) or len(name.encode()) > 255 or row.get("size") is None:
            continue
        entries.append({"id": key, "name": name, "size": int(row["size"]),
                        "rev": row.get("rev") or row.get("eTag") or row.get("version")})
    return entries, next_page


def download(provider, token, file):
    key = quote(file["id"], safe="")
    if provider == "google":
        result = request(GOOGLE + "/" + key + "?alt=media", token, raw=True)
        version = request(GOOGLE + "/" + key + "?fields=version", token)["version"]
        if version != file["rev"]:
            raise Failure(412)
    elif provider == "dropbox":
        args = {"path": "rev:" + file["rev"]}
        result = request(CONTENT + "download", token, method="POST", raw=True,
                         headers={"Dropbox-API-Arg": json.dumps(args)})
    else:
        url = GRAPH + "/items/" + key
        if request(url + "?$select=eTag", token)["eTag"] != file["rev"]:
            raise Failure(412)
        result = request(url + "/content", token, raw=True, graph_redirect=True)
        if request(url + "?$select=eTag", token)["eTag"] != file["rev"]:
            raise Failure(412)
    if len(result) != file["size"]:
        raise Failure(412)
    return result


def upload(provider, token, name, content):
    """Create only. Drive permits duplicate names. Never retry a creation automatically."""
    if provider == "google":
        if len(content) > 5_000_000:
            raise Failure(413)
        boundary = secrets.token_hex(24)
        sep = b"--" + boundary.encode()
        metadata = json.dumps({"name": name}).encode()
        body = (sep + b"\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n" + metadata +
                b"\r\n" + sep + b"\r\nContent-Type: application/octet-stream\r\n\r\n" + content +
                b"\r\n" + sep + b"--\r\n")
        request("https://www.googleapis.com/upload/drive/v3/files?uploadType=multipart", token,
                method="POST", headers={"Content-Type": "multipart/related; boundary=" + boundary}, body=body)
    elif provider == "dropbox":
        args = {"path": "/" + name, "mode": "add", "autorename": False, "strict_conflict": True}
        request(CONTENT + "upload", token, method="POST", body=content,
                headers={"Content-Type": "application/octet-stream", "Dropbox-API-Arg": json.dumps(args)})
    else:
        # Resolve the app root first so the first transfer also creates the folder.
        root = request(GRAPH + "/special/approot?$select=id", token)["id"]
        url = GRAPH + "/items/" + quote(root, safe="") + ":/" + quote(name, safe="") + ":/content"
        request(url + "?@microsoft.graph.conflictBehavior=fail", token, method="PUT",
                body=content, headers={"Content-Type": "application/octet-stream", "If-None-Match": "*"})
