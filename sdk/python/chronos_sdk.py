import requests
import uuid
import json
from typing import Optional, Dict, Any, List

class ChronosClient:
    def __init__(self, base_url: str = "http://localhost:8080"):
        self.base_url = base_url

    def create_branch(self, name: str, source_snapshot_id: Optional[str] = None) -> Dict[str, Any]:
        payload = {"name": name, "source_snapshot_id": source_snapshot_id}
        response = requests.post(f"{self.base_url}/branches", json=payload)
        response.raise_for_status()
        return response.json()

    def list_branches(self) -> List[Dict[str, Any]]:
        response = requests.get(f"{self.base_url}/branches")
        response.raise_for_status()
        return response.json()

    def create_snapshot(self, branch_id: str, data: Any, parent_id: Optional[str] = None, metadata: Optional[Dict[str, str]] = None) -> Dict[str, Any]:
        payload = {
            "branch_id": branch_id,
            "parent_id": parent_id,
            "metadata": metadata or {},
            "data": data
        }
        response = requests.post(f"{self.base_url}/snapshots", json=payload)
        response.raise_for_status()
        return response.json()

    def get_snapshot(self, snapshot_id: str) -> Dict[str, Any]:
        response = requests.get(f"{self.base_url}/snapshots/{snapshot_id}")
        response.raise_for_status()
        return response.json()

class ChronosAgentWrapper:
    """A helper to wrap agent reasoning steps with ChronosDB snapshots."""
    def __init__(self, client: ChronosClient, branch_name: str):
        self.client = client
        self.branch = self.client.create_branch(branch_name)
        self.current_snapshot_id = None

    def record_step(self, data: Any, metadata: Optional[Dict[str, str]] = None):
        snapshot = self.client.create_snapshot(
            branch_id=self.branch["id"],
            data=data,
            parent_id=self.current_snapshot_id,
            metadata=metadata
        )
        self.current_snapshot_id = snapshot["id"]
        return snapshot
