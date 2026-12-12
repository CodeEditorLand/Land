"""Read one selected language artifact; no model, shell or database access."""

import hashlib
import json
import re
from pathlib import Path

ID = re.compile(r"[a-z][a-z0-9._-]{0,127}\Z")


def require_text(value, name, maximum=10000):
	if not isinstance(value, str) or not value.strip() or len(value) > maximum:
		raise ValueError(f"invalid {name}")
	return value


def require_id(value, name):
	if not isinstance(value, str) or not ID.fullmatch(value):
		raise ValueError(f"invalid {name}")
	return value


def unique(items, name):
	if not isinstance(items, list):
		raise ValueError(f"invalid {name}")
	result = {}
	for item in items:
		if not isinstance(item, dict):
			raise ValueError(f"invalid {name} item")
		key = require_id(item.get("id"), name)
		if key in result:
			raise ValueError(f"duplicate {name}: {key}")
		result[key] = item
	return result


class Language:
	def __init__(self, path):
		raw = Path(path).read_bytes()
		if len(raw) > 2_000_000:
			raise ValueError("language artifact exceeds size bound")
		record = json.loads(raw)
		if record.get("schema") != "language.selection@1":
			raise ValueError("unsupported language schema")
		self.digest = hashlib.sha256(raw).hexdigest()
		self.project = require_id(record.get("project"), "project")
		self.terms = unique(record.get("terms"), "term")
		self.queries = unique(record.get("queries"), "query")
		for term in self.terms.values():
			for k in ("label", "definition", "scope", "source", "status"):
				require_text(term.get(k), k)
			if term["status"] not in (
				"candidate",
				"observed",
				"selected",
				"historical",
			):
				raise ValueError("invalid status")
		for query in self.queries.values():
			require_text(query.get("query"), "query")
			require_text(query.get("instructions"), "instructions")

	def manifest(self):
		return {
			"schema": "language.selection@1",
			"project": self.project,
			"sha256": self.digest,
			"term_ids": sorted(self.terms),
			"query_ids": sorted(self.queries),
		}

	def refine(self, query_id, term_ids, question=None):
		profile = self.queries[query_id]
		if len(term_ids) > 32 or len(set(term_ids)) != len(term_ids):
			raise ValueError("invalid term selection")
		terms = [self.terms[key] for key in term_ids]
		query = profile["query"]
		if question is not None:
			query += "\nQuestion: " + require_text(question, "question", 4000)
		# Data, not system instructions. This does not execute the query or grant authority.
		return {
			"project": self.project,
			"language_sha256": self.digest,
			"query_id": query_id,
			"query": query,
			"instructions": profile["instructions"],
			"terms": terms,
			"authority": "none",
		}
