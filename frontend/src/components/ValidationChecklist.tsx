export function ValidationChecklist() {
  return (
    <aside className="panel">
      <p className="eyebrow">VALIDATION CHECKLIST</p>
      <h3>Assessment workflow</h3>
      <ol className="steps">
        <li>Seed Admin and James Bond</li>
        <li>Login as Admin and verify 2FA</li>
        <li>Create exactly five tasks</li>
        <li>Assign exactly three tasks to James Bond</li>
        <li>Login as James Bond and verify 2FA</li>
        <li>Confirm task creation returns 403</li>
        <li>Load three assigned tasks (cache miss)</li>
        <li>Load again and confirm cache hit</li>
      </ol>
      <p className="muted small">
        The Rust API is the source of truth. The frontend contains no hard-coded
        task list.
      </p>
    </aside>
  );
}
