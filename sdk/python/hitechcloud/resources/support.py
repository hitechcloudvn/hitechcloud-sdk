"""Support resource (13 endpoints)"""

from typing import Optional

from .base import BaseResource


class SupportResource(BaseResource):
    """Support: tickets, departments, news, knowledgebase"""

    def list_tickets(self, page: Optional[int] = None, per_page: Optional[int] = None) -> dict:
        """GET /tickets - List support tickets"""
        params = {}
        if page is not None:
            params["page"] = page
        if per_page is not None:
            params["per_page"] = per_page
        return self._http.get("/tickets", params)

    def create_ticket(self, subject: str, message: str, department_id: int,
                      priority: Optional[str] = None, service_id: Optional[int] = None) -> dict:
        """POST /tickets - Create new support ticket"""
        data = {
            "subject": subject,
            "message": message,
            "department_id": department_id,
        }
        if priority:
            data["priority"] = priority
        if service_id is not None:
            data["service_id"] = service_id
        return self._http.post("/tickets", data)

    def get_ticket(self, ticket_number: str) -> dict:
        """GET /tickets/{number} - Get ticket details with replies"""
        return self._http.get(f"/tickets/{ticket_number}")

    def reply(self, ticket_number: str, message: str) -> dict:
        """POST /tickets/{number} - Reply to ticket"""
        return self._http.post(f"/tickets/{ticket_number}", {"message": message})

    def get_attachment(self, file: str) -> dict:
        """GET /ticket/attachment/{file} - Get ticket attachment"""
        return self._http.get(f"/ticket/attachment/{file}")

    def reopen(self, ticket_number: str) -> dict:
        """PUT /tickets/{number}/open - Re-open closed ticket"""
        return self._http.put(f"/tickets/{ticket_number}/open")

    def close(self, ticket_number: str) -> dict:
        """PUT /tickets/{number}/close - Close ticket"""
        return self._http.put(f"/tickets/{ticket_number}/close")

    def list_departments(self) -> dict:
        """GET /ticket/departments - List ticket departments"""
        return self._http.get("/ticket/departments")

    def list_news(self) -> dict:
        """GET /news - List news"""
        return self._http.get("/news")

    def get_news(self, news_id: int) -> dict:
        """GET /news/{news_id} - Get news item details"""
        return self._http.get(f"/news/{news_id}")

    def list_knowledgebase_categories(self) -> dict:
        """GET /knowledgebase - List knowledgebase categories"""
        return self._http.get("/knowledgebase")

    def get_knowledgebase_category(self, category_id: int) -> dict:
        """GET /knowledgebase/{category_id} - Get category with articles"""
        return self._http.get(f"/knowledgebase/{category_id}")

    def get_knowledgebase_article(self, article_id: int) -> dict:
        """GET /knowledgebase/article/{article_id} - Get article details"""
        return self._http.get(f"/knowledgebase/article/{article_id}")
