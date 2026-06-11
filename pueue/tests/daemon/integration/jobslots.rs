use pueue_lib::task::*;

use crate::{helper::*, internal_prelude::*};

/// Regression test for the EVA jobslot fork (`eva-jobslots`).
///
/// The global `max_jobs` budget must be enforced for *every* group, including
/// unlimited ones (`parallel_tasks == 0`). An earlier port of the patch to pueue v4
/// put the unlimited-group early-return *before* the budget check in
/// `get_next_task_id`, so a task in an unlimited group started without the budget ever
/// being consulted — the global limit was silently bypassed for exactly the
/// "no per-group cap, bound me only by the global budget" configuration.
///
/// Here: budget of 5 slots, an unlimited group, a running task already claiming 4. A
/// second task wanting 4 more (4 + 4 = 8 > 5) must stay queued.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_max_jobs_enforced_in_unlimited_group() -> Result<()> {
    let daemon = daemon_with_max_jobs(5).await?;
    let shared = &daemon.settings.shared;

    // An unlimited group: no per-group parallelism cap, only the global budget.
    add_group_with_slots(shared, "unlimited", 0).await?;

    // Task 0 claims 4 of the 5 available slots and should start immediately.
    assert_success(add_task_to_group_with_jobs(shared, "sleep 600", "unlimited", 4).await?);
    wait_for_task_condition(shared, 0, Task::is_running).await?;

    // Task 1 wants 4 more slots; 4 + 4 = 8 exceeds the budget of 5, so it must NOT start.
    assert_success(add_task_to_group_with_jobs(shared, "sleep 600", "unlimited", 4).await?);

    // Give the task handler several poll cycles (300ms each). If the budget were being
    // bypassed for unlimited groups (the bug), task 1 would have started by now.
    sleep_ms(900).await;

    let state = get_state(shared).await?;
    let task = state.tasks.get(&1).unwrap();
    assert!(
        task.is_queued(),
        "Task 1 should still be queued (budget exhausted), but its status is {:?}",
        task.status
    );

    Ok(())
}

/// Companion to the regression test above: confirm the fix doesn't over-restrict.
///
/// An unlimited group should still run tasks freely *up to* the global budget. With a
/// budget of 3 and five single-slot tasks, exactly three run and two stay queued.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_max_jobs_allows_up_to_budget_in_unlimited_group() -> Result<()> {
    let daemon = daemon_with_max_jobs(3).await?;
    let shared = &daemon.settings.shared;

    add_group_with_slots(shared, "unlimited", 0).await?;

    // Five single-slot tasks; the budget of 3 should let exactly three run.
    for _ in 0..5 {
        assert_success(add_task_to_group_with_jobs(shared, "sleep 600", "unlimited", 1).await?);
    }

    // Tasks 0..3 fill the budget and should be running.
    for task_id in 0..3 {
        wait_for_task_condition(shared, task_id, Task::is_running).await?;
    }

    // Tasks 3 and 4 are over budget and must stay queued.
    sleep_ms(900).await;
    let state = get_state(shared).await?;
    for task_id in 3..5 {
        let task = state.tasks.get(&task_id).unwrap();
        assert!(
            task.is_queued(),
            "Task {task_id} should still be queued (budget exhausted), but its status is {:?}",
            task.status
        );
    }

    Ok(())
}
