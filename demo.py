import sys
import os
sys.path.append(os.path.join(os.getcwd(), "sdk/python"))

from chronos_sdk import ChronosClient, ChronosAgentWrapper
import time

def run_demo():
    client = ChronosClient()
    
    print("--- ChronosDB Demo: Time-Travel Debugging for AI Agents ---")
    
    # 1. Start a new reasoning chain
    agent = ChronosAgentWrapper(client, "research-task-001")
    print(f"Started branch: {agent.branch['name']} (ID: {agent.branch['id']})")
    
    # 2. Record steps
    print("\nRecording reasoning steps...")
    agent.record_step({"thought": "I should search for Rust trends in 2026.", "action": "search"})
    print("Step 1 recorded.")
    
    agent.record_step({"thought": "Found trends: AI infrastructure is key.", "observation": "Trends list..."})
    print("Step 2 recorded.")
    
    checkpoint_id = agent.current_snapshot_id
    print(f"Checkpoint created at Step 2: {checkpoint_id}")
    
    agent.record_step({"thought": "I will conclude that Python is obsolete.", "action": "conclude"})
    print("Step 3 recorded (Final step with a potential error).")
    
    # 3. Time-Travel: Branch from checkpoint
    print("\n--- Time-Travel: Branching from Step 2 to fix the reasoning ---")
    new_branch = client.create_branch("fixed-research-task", source_snapshot_id=checkpoint_id)
    print(f"Created new branch: {new_branch['name']} from checkpoint {checkpoint_id}")
    
    # 4. Resume from new branch
    new_agent = ChronosAgentWrapper(client, "fixed-research-task")
    new_agent.current_snapshot_id = checkpoint_id
    
    new_agent.record_step({"thought": "Actually, Python is still very relevant for high-level AI orchestration.", "action": "correct-conclusion"})
    print("New Step 3 recorded in the 'fixed' branch.")
    
    # 5. Verify branches
    branches = client.list_branches()
    print("\nTotal branches in ChronosDB:")
    for b in branches:
        print(f"- {b['name']} (Head: {b['head_id']})")

if __name__ == "__main__":
    run_demo()
