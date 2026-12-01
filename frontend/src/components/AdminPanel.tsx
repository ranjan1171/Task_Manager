import type { Task, TaskPriority, TaskStatus } from "../types";

interface AdminPanelProps {
  tasks: Task[];
  selectedIds: string[];
  title: string;
  description: string;
  priority: TaskPriority;
  busy: boolean;
  onTitleChange: (value: string) => void;
  onDescriptionChange: (value: string) => void;
  onPriorityChange: (value: TaskPriority) => void;
  onToggleSelect: (taskId: string, checked: boolean) => void;
  onCreateTask: () => void;
  onAssignSelected: () => void;
  onRefreshTasks: () => void;
  onUpdateStatus: (taskId: string, status: TaskStatus) => void;
}

export function AdminPanel({
  tasks,
  selectedIds,
  title,
  description,
  priority,
  busy,
  onTitleChange,
  onDescriptionChange,
  onPriorityChange,
  onToggleSelect,
  onCreateTask,
  onAssignSelected,
  onRefreshTasks,
  onUpdateStatus,
}: AdminPanelProps) {
  const assignedToBondCount = tasks.filter(
    (task) => task.assigned_to === "jamesbond@example.com"
  ).length;

  return (
    <>
      <h3>Create a task</h3>
      <label>
        Task title
        <input
          value={title}
          onChange={(e) => onTitleChange(e.target.value)}
          placeholder="e.g. Review API documentation"
          disabled={busy}
        />
      </label>

      <label>
        Description
        <textarea
          value={description}
          onChange={(e) => onDescriptionChange(e.target.value)}
          disabled={busy}
        />
      </label>

      <label>
        Priority
        <select
          value={priority}
          onChange={(e) => onPriorityChange(e.target.value as TaskPriority)}
          disabled={busy}
        >
          <option value="low">Low</option>
          <option value="medium">Medium</option>
          <option value="high">High</option>
        </select>
      </label>

      <button onClick={onCreateTask} disabled={busy || !title.trim()}>
        Create task
      </button>

      <div className="divider" />

      <div className="section-heading">
        <div>
          <h3>Assign tasks to James Bond</h3>
          <p className="muted">
            Create 5 tasks, select 3, then assign them to{" "}
            <code>jamesbond@example.com</code>.
          </p>
        </div>
        <button
          type="button"
          className="secondary"
          onClick={onRefreshTasks}
          disabled={busy}
        >
          Refresh list
        </button>
      </div>

      <div className="task-list">
        {tasks.map((task) => (
          <div className="select-task" key={task.id}>
            <input
              type="checkbox"
              aria-label={`Select ${task.title}`}
              checked={selectedIds.includes(task.id)}
              disabled={busy || task.assigned_to === "jamesbond@example.com"}
              onChange={(e) => onToggleSelect(task.id, e.target.checked)}
            />
            <div className="task-meta">
              <strong>{task.title}</strong>
              <small>
                {task.priority} · {task.status} ·{" "}
                {task.assigned_to
                  ? `Assigned to ${task.assigned_to}`
                  : "Unassigned"}
              </small>
            </div>
            <select
              aria-label={`Status for ${task.title}`}
              className="inline-select"
              value={task.status}
              disabled={busy}
              onChange={(e) =>
                onUpdateStatus(task.id, e.target.value as TaskStatus)
              }
            >
              <option value="todo">todo</option>
              <option value="in_progress">in_progress</option>
              <option value="done">done</option>
            </select>
          </div>
        ))}
        {tasks.length === 0 && (
          <p className="muted">
            No tasks in the database yet. Create a task above to get started.
          </p>
        )}
      </div>

      <button
        onClick={onAssignSelected}
        disabled={busy || selectedIds.length === 0}
      >
        Assign selected ({selectedIds.length})
      </button>

      <p className="muted small">
        Total tasks in database: {tasks.length} · Assigned to James Bond:{" "}
        {assignedToBondCount}
      </p>
    </>
  );
}
