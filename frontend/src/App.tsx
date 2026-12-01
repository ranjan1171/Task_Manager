import { useEffect, useState } from "react";
import { api } from "./api";
import { AdminPanel } from "./components/AdminPanel";
import { LoginPanel } from "./components/LoginPanel";
import { StaffPanel } from "./components/StaffPanel";
import { StatusBanner } from "./components/StatusBanner";
import { ValidationChecklist } from "./components/ValidationChecklist";
import type {
  Notice,
  Session,
  Task,
  TaskPriority,
  TaskStatus,
} from "./types";

export default function App() {
  const [email, setEmail] = useState("admin@example.com");
  const [password, setPassword] = useState("Password123!");
  const [challenge, setChallenge] = useState("");
  const [code, setCode] = useState("");
  const [session, setSession] = useState<Session | null>(null);
  const [myTasks, setMyTasks] = useState<Task[]>([]);
  const [totalAssigned, setTotalAssigned] = useState<number | null>(null);
  const [adminTasks, setAdminTasks] = useState<Task[]>([]);
  const [selectedIds, setSelectedIds] = useState<string[]>([]);
  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [priority, setPriority] = useState<TaskPriority>("medium");
  const [notice, setNotice] = useState<Notice | null>(null);
  const [busy, setBusy] = useState(false);
  const [cacheHit, setCacheHit] = useState<boolean | null>(null);

  async function run<T>(
    action: () => Promise<T>,
    onSuccess?: (data: T) => void
  ) {
    setBusy(true);
    setNotice(null);
    try {
      const result = await action();
      onSuccess?.(result);
    } catch (err) {
      setNotice({
        kind: "error",
        text: err instanceof Error ? err.message : "Something went wrong",
      });
    } finally {
      setBusy(false);
    }
  }

  async function loadAdminTasks(token: string, preserveNotice = false) {
    setBusy(true);
    if (!preserveNotice) setNotice(null);
    try {
      const res = await api.listTasks(token);
      setAdminTasks(res.tasks);
    } catch (err) {
      setNotice({
        kind: "error",
        text: err instanceof Error ? err.message : "Failed to load tasks",
      });
    } finally {
      setBusy(false);
    }
  }

  useEffect(() => {
    if (session?.role === "admin") {
      void loadAdminTasks(session.token, true);
    }
  }, [session?.token, session?.role]);

  function handleLogout() {
    setSession(null);
    setMyTasks([]);
    setTotalAssigned(null);
    setAdminTasks([]);
    setSelectedIds([]);
    setChallenge("");
    setCode("");
    setCacheHit(null);
    setNotice(null);
  }

  async function startLogin() {
    await run(
      () => api.login(email, password),
      (res) => {
        setChallenge(res.login_challenge_id);
        setCode("");
        setNotice({
          kind: "success",
          text: "2FA challenge created. Retrieve the verification code below.",
        });
      }
    );
  }

  async function getCode() {
    await run(
      () => api.latestCode(email),
      (res) => {
        const match = String(res.body).match(/code is: (\d{6})/);
        if (match) {
          setCode(match[1]);
          setNotice({
            kind: "success",
            text: `Loaded latest development code for ${res.recipient}.`,
          });
        } else {
          setNotice({
            kind: "error",
            text: "No 6-digit code found in the latest development email.",
          });
        }
      }
    );
  }

  async function finishLogin() {
    await run(
      () => api.verify(challenge, code),
      (res) => {
        setSession({
          token: res.access_token,
          email: res.user.email,
          role: res.user.role,
        });
        setChallenge("");
        setCode("");
        setNotice({
          kind: "success",
          text: `Signed in as ${res.user.email} (${res.user.role}).`,
        });
      }
    );
  }

  async function loadMyTasks() {
    if (!session) return;
    await run(
      () => api.myTasks(session.token),
      (res) => {
        setMyTasks(res.tasks);
        setTotalAssigned(res.summary.total_assigned_tasks);
        setCacheHit(res.cache.hit);
      }
    );
  }

  async function addTask() {
    if (!session) return;
    await run(
      () => api.createTask(session.token, title, description, priority),
      (res) => {
        setAdminTasks((prev) => [...prev, res.task]);
        setTitle("");
        setDescription("");
        setNotice({ kind: "success", text: "Task created successfully." });
      }
    );
  }

  async function assignSelected() {
    if (!session) return;
    await run(
      () => api.assign(session.token, selectedIds),
      (res) => {
        setAdminTasks((prev) =>
          prev.map((task) =>
            selectedIds.includes(task.id)
              ? { ...task, assigned_to: res.assignee_email }
              : task
          )
        );
        setSelectedIds([]);
        setNotice({
          kind: "success",
          text: `Assigned ${res.assigned_count} task(s) to ${res.assignee_email} and invalidated staff cache.`,
        });
      }
    );
  }

  async function updateTaskStatus(taskId: string, status: TaskStatus) {
    if (!session) return;
    await run(
      () => api.updateTask(session.token, taskId, { status }),
      (updated) => {
        setAdminTasks((prev) =>
          prev.map((task) => (task.id === updated.id ? updated : task))
        );
        setNotice({
          kind: "success",
          text: `Updated "${updated.title}" status to ${updated.status}.`,
        });
      }
    );
  }

  async function seed() {
    await run(
      () => api.seed(),
      (res) =>
        setNotice({
          kind: "success",
          text: `Seed complete (${res.admin_email}, ${res.staff_email}). Default password: ${res.default_password}`,
        })
    );
  }

  return (
    <main className="shell">
      <header>
        <div>
          <p className="eyebrow">RUST + REACT ASSESSMENT</p>
          <h1>Task Manager</h1>
          <p className="muted">
            Authentication · 2FA · RBAC · SQLite Migrations · Per-User Cache
          </p>
        </div>
        <div className="header-actions">
          <button className="secondary" onClick={seed} disabled={busy}>
            Seed demo users
          </button>
          {session && (
            <button className="secondary" onClick={handleLogout} disabled={busy}>
              Log out
            </button>
          )}
        </div>
      </header>

      <StatusBanner notice={notice} busy={busy} />

      {!session ? (
        <LoginPanel
          email={email}
          password={password}
          challenge={challenge}
          code={code}
          busy={busy}
          onEmailChange={(value) => {
            setEmail(value);
            setChallenge("");
            setCode("");
          }}
          onPasswordChange={setPassword}
          onCodeChange={setCode}
          onStartLogin={startLogin}
          onGetCode={getCode}
          onVerifyLogin={finishLogin}
        />
      ) : (
        <div className="layout">
          <section className="panel">
            <div className="section-heading">
              <div>
                <p className="eyebrow">SIGNED IN AS</p>
                <h2>{session.email}</h2>
              </div>
              <span className={`role ${session.role}`}>{session.role}</span>
            </div>

            {session.role === "admin" ? (
              <AdminPanel
                tasks={adminTasks}
                selectedIds={selectedIds}
                title={title}
                description={description}
                priority={priority}
                busy={busy}
                onTitleChange={setTitle}
                onDescriptionChange={setDescription}
                onPriorityChange={setPriority}
                onToggleSelect={(id, checked) =>
                  setSelectedIds((prev) =>
                    checked ? [...prev, id] : prev.filter((item) => item !== id)
                  )
                }
                onCreateTask={addTask}
                onAssignSelected={assignSelected}
                onRefreshTasks={() => void loadAdminTasks(session.token)}
                onUpdateStatus={(taskId, status) =>
                  void updateTaskStatus(taskId, status)
                }
              />
            ) : (
              <StaffPanel
                tasks={myTasks}
                totalAssigned={totalAssigned}
                cacheHit={cacheHit}
                busy={busy}
                onLoadTasks={() => void loadMyTasks()}
                onTestForbiddenCreate={() =>
                  void run(() =>
                    api.createTask(
                      session.token,
                      "Unauthorized task",
                      "Must be forbidden",
                      "low"
                    )
                  )
                }
              />
            )}
          </section>

          <ValidationChecklist />
        </div>
      )}

      <footer>
        Local development demo · Rust API on :8080 · React UI on :5173
      </footer>
    </main>
  );
}
