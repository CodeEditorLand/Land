"""Actual Hindsight HTTP extension; read-only exact term and profile lookup."""

import hmac
import os
from typing import Annotated

from fastapi import APIRouter
from fastapi import Header
from fastapi import HTTPException
from hindsight_api.extensions.http import HttpExtension
from pydantic import BaseModel
from pydantic import Field

from .language import Language


class RefineRequest(BaseModel):
	query_id: str = Field(max_length=128)
	term_ids: list[str] = Field(default_factory=list, max_length=32)
	question: str | None = Field(default=None, max_length=4000)


class LanguageExtension(HttpExtension):
	def __init__(self, config):
		super().__init__(config)
		self.language = Language(config["language_path"])
		self.key = os.environ.get("HINDSIGHT_API_TENANT_API_KEY", "")
		if not self.key or self.key.startswith("REPLACE_"):
			raise ValueError("local API key required for language extension")

	def authorize(self, authorization):
		wanted = ("Bearer " + self.key).encode("utf-8")
		supplied = (authorization or "").encode("utf-8")
		if not hmac.compare_digest(wanted, supplied):
			raise HTTPException(status_code=401, detail="Unauthorized")

	def get_router(self, memory):
		router = APIRouter(prefix="/language", tags=["Language"])

		@router.get("/manifest")
		async def manifest(
			authorization: Annotated[str | None, Header()] = None,
		):
			self.authorize(authorization)
			return self.language.manifest()

		@router.post("/refine")
		async def refine(
			request: RefineRequest,
			authorization: Annotated[str | None, Header()] = None,
		):
			self.authorize(authorization)
			try:
				return self.language.refine(
					request.query_id, request.term_ids, request.question
				)
			except KeyError:
				raise HTTPException(
					status_code=404, detail="Unknown term or query identity"
				)
			except ValueError as exc:
				raise HTTPException(status_code=422, detail=str(exc))

		return router
