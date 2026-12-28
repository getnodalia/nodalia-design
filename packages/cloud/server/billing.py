# SPDX-License-Identifier: MIT
"""Stripe sandbox only. A server-side allowlist owns prices and storage limits."""
import json
import os
import threading
import urllib.parse
import urllib.request
from urllib.error import URLError

from storage import Failure, transaction

LOCK = threading.Lock()
LIMITS = {"free": 2, "plus": 100, "pro": 200}


class Billing:
    def __init__(self, origin):
        self.home = origin + "/cuenta/"
        self.secret = os.getenv("STRIPE_TEST_KEY", "")
        self.prices = {p: os.getenv("STRIPE_TEST_" + p.upper(), "") for p in ("plus", "pro")}

    def enabled(self):
        return self.secret.startswith("sk_test_") and all(v.startswith("price_") for v in self.prices.values()) and len(set(self.prices.values())) == 2

    def request(self, path, values, key=None, read=False):
        headers = {"Authorization": "Bearer " + self.secret}
        if key:
            headers["Idempotency-Key"] = key
        url = "https://api.stripe.com/v1/" + path
        params = urllib.parse.urlencode(values)
        req = urllib.request.Request(url + ("?" + params if read else ""),
                                     None if read else params.encode(), headers=headers)
        try:
            with urllib.request.urlopen(req, timeout=10) as response:
                return json.load(response)
        except (URLError, ValueError, TimeoutError):
            raise Failure(503) from None

    def reconcile(self, file, name, customer):
        result = self.request("subscriptions", {"customer": customer, "limit": 100}, read=True)
        if result.get("has_more"):
            raise Failure(503)
        plans = ["free"]
        for sub in result["data"]:
            if sub["customer"] == customer and sub["status"] == "active":
                for item in sub["items"]["data"]:
                    plans.extend(p for p, price in self.prices.items() if item["price"]["id"] == price)
        plan = max(plans, key=LIMITS.get)
        with transaction(file, True) as db:
            db.execute("UPDATE profiles SET plan=? WHERE name=?", (plan, name))
            db.execute("UPDATE spaces SET quota=? WHERE name=?", (LIMITS[plan] * 10**9, name))
        return plan

    def run(self, file, name, route, data):
        if not self.enabled():
            raise Failure(403)
        if not LOCK.acquire(False):
            raise Failure(429)
        try:
            with transaction(file) as db:
                customer = db.execute("SELECT customer FROM profiles WHERE name=?", (name,)).fetchone()[0]
            if route == "refresh":
                return {"plan": self.reconcile(file, name, customer) if customer else "free"}
            if route == "portal" and customer:
                session = self.request("billing_portal/sessions", {"customer": customer, "return_url": self.home})
            elif route == "checkout" and data.get("plan") in self.prices:
                if not customer:
                    customer = self.request("customers", {}, "nodalia-create-" + name)["id"]
                    with transaction(file, True) as db:
                        db.execute("UPDATE profiles SET customer=? WHERE name=?", (customer, name))
                if self.reconcile(file, name, customer) != "free":
                    raise Failure(409)
                pending = self.request("checkout/sessions", {"customer": customer, "status": "open"}, read=True)
                if pending["data"]:
                    session = pending["data"][0]
                    if session.get("metadata", {}).get("plan") != data["plan"]:
                        raise Failure(409)
                else:
                    session = self.request("checkout/sessions", {
                        "mode": "subscription", "customer": customer, "line_items[0][quantity]": 1,
                        "line_items[0][price]": self.prices[data["plan"]], "metadata[plan]": data["plan"],
                        "success_url": self.home + "#volver", "cancel_url": self.home,
                    })
            else:
                raise Failure(400)
            return {"url": session["url"]}
        finally:
            LOCK.release()
