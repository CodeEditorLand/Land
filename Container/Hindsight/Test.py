#!/usr/bin/env python3
import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "Extension"))
from linguistic.language import Language
from Provision import plan


class Tests(unittest.TestCase):
	def setUp(self):
		self.path = ROOT / "Language/Example.json"
		self.language = Language(self.path)

	def test_refine(self):
		out = self.language.refine(
			"selection.resolve",
			["maintain.knowledge.redb"],
			"What is selected?",
		)
		self.assertEqual(out["authority"], "none")
		self.assertEqual(out["terms"][0]["status"], "observed")
		self.assertEqual(out["language_sha256"], self.language.digest)

	def test_unknown(self):
		with self.assertRaises(KeyError):
			self.language.refine("selection.resolve", ["missing"])
		with self.assertRaises(KeyError):
			self.language.refine("missing", [])

	def test_duplicate(self):
		with self.assertRaises(ValueError):
			self.language.refine(
				"selection.resolve", ["maintain.knowledge.redb"] * 2
			)

	def test_schema_refusal(self):
		data = json.loads(self.path.read_text())
		data["schema"] = "unsupported@2"
		with tempfile.TemporaryDirectory() as d:
			p = Path(d) / "input.json"
			p.write_text(json.dumps(data))
			with self.assertRaises(ValueError):
				Language(p)

	def test_generalize(self):
		data = json.loads(self.path.read_text())
		data["project"] = "other-project"
		data["terms"] = [
			{
				"id": "transaction",
				"label": "Transaction",
				"definition": "A bounded unit of work.",
				"scope": "Example only",
				"source": "Synthetic test",
				"status": "candidate",
			}
		]
		with tempfile.TemporaryDirectory() as d:
			p = Path(d) / "input.json"
			p.write_text(json.dumps(data))
			other = Language(p)
			self.assertEqual(other.project, "other-project")
			self.assertNotEqual(other.digest, self.language.digest)
			self.assertEqual(
				other.refine("selection.resolve", ["transaction"])["terms"][0][
					"id"
				],
				"transaction",
			)
			self.assertEqual(
				plan(other.project)["knowledge_banks"],
				["other-project-reference-reviewed"],
			)


if __name__ == "__main__":
	unittest.main()
