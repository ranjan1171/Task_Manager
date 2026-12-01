import type { Task } from "../types";

interface StaffPanelProps {
  tasks: Task[];
  totalAssigned: number | null;
  cacheHit: boolean | null;
  busy: boolean;
  onLoadTasks: () => void;
  onTestForbiddenCreate: () => void;
}

export function StaffPanel({
  tasks,
  totalAssigned,
  cacheHit,
  busy,
  onLoadTasks,
  onTestForbiddenCreate,
}: StaffPanelProps) {
  return (
    <>
      <h3>My assigned tasks</h3>
      <p className="muted">
        Only tasks assigned to the authenticated staff user are returned from{" "}
        <code>GET /tasks/view-my-tasks</code>.
      </p>

      <div>
        <button onClick={onLoadTasks} disabled={busy}>
          Load my tasks
        </button>
        <button
          type="button"
          className="danger"
          onClick={onTestForbiddenCreate}
          disabled={busy}
        >
          Test forbidden task creation (403)
        </button>
      </div>

      {cacheHit !== null && (
        <p className="cache">
          Summary: <strong>{totalAssigned ?? tasks.length}</strong> assigned ·{" "}
          Last response:{" "}
          <strong>
            {cacheHit ? "CACHE HIT (cache.hit = true)" : "DATABASE (cache.hit = false)"}
          </strong>
        </p>
      )}

      <div className="task-list">
        {tasks.map((task) => (
          <article className="task" key={task.id}>
            <div>
              <strong>{task.title}</strong>
              <p>{task.description || "No description provided."}</p>
              <small className="muted">
                Status: {task.status} · Assigned to: {task.assigned_to ?? "—"}
              </small>
            </div>
            <span className={`priority ${task.priority}`}>{task.priority}</span>
          </article>
        ))}
        {tasks.length === 0 && (
          <p className="muted">
            {cacheHit === null
              ? "Click 'Load my tasks' to fetch your tasks from the Rust API."
              : "No tasks are currently assigned to your account."}
          </p>
        )}
      </div>

      <button
        type="button"
        className="secondary"
        onClick={onLoadTasks}
        disabled={busy}
      >
        Call endpoint again (verify cache hit)
      </button>
    </>
  );
}
