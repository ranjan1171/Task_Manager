import type {
  AssignResponse,
  CreateTaskResponse,
  EmailLogResponse,
  LoginResponse,
  MyTasksResponse,
  SeedResponse,
  Task,
  TaskListResponse,
  TaskPriority,
  TaskStatus,
  VerifyResponse,
} from "./types";

const API = import.meta.env.VITE_API_URL || "http://localhost:8080";

interface ApiErrorPayload {
  error?: string;
}

export async function request<T>(
  path: string,
  options: {
    method?: string;
    body?: string;
    headers?: Record<string, string>;
  } = {},
  token?: string
): Promise<T> {
  const headers: Record<string, string> = {
    "Content-Type": "application/json",
    ...(token ? { Authorization: `Bearer ${token}` } : {}),
    ...options.headers,
  };

  const response = await fetch(`${API}${path}`, {
    method: options.method ?? "GET",
    body: options.body,
    headers,
  });

  const data = (await response.json().catch(() => ({}))) as ApiErrorPayload & T;
  if (!response.ok) {
    throw new Error(data.error || `Request failed (${response.status})`);
  }
  return data;
}

export const api = {
  seed: () => request<SeedResponse>("/seed/users", { method: "POST", body: "{}" }),

  login: (email: string, password: string) =>
    request<LoginResponse>("/auth/login", {
      method: "POST",
      body: JSON.stringify({ email, password }),
    }),

  latestCode: (email?: string) => {
    const query = email ? `?email=${encodeURIComponent(email.trim())}` : "";
    return request<EmailLogResponse>(`/dev/email-logs/latest${query}`);
  },

  verify: (login_challenge_id: string, code: string) =>
    request<VerifyResponse>("/auth/verify-2fa", {
      method: "POST",
      body: JSON.stringify({ login_challenge_id, code }),
    }),

  listTasks: (token: string) => request<TaskListResponse>("/tasks", {}, token),

  createTask: (
    token: string,
    title: string,
    description: string,
    priority: TaskPriority
  ) =>
    request<CreateTaskResponse>(
      "/tasks",
      {
        method: "POST",
        body: JSON.stringify({ title, description, priority }),
      },
      token
    ),

  assign: (
    token: string,
    task_ids: string[],
    assignee_email = "jamesbond@example.com"
  ) =>
    request<AssignResponse>(
      "/tasks/assign",
      {
        method: "POST",
        body: JSON.stringify({ task_ids, assignee_email }),
      },
      token
    ),

  updateTask: (
    token: string,
    taskId: string,
    updates: Partial<Pick<Task, "title" | "description" | "status" | "priority">> & {
      status?: TaskStatus;
    }
  ) =>
    request<Task>(
      `/tasks/${encodeURIComponent(taskId)}`,
      {
        method: "PATCH",
        body: JSON.stringify(updates),
      },
      token
    ),

  myTasks: (token: string) =>
    request<MyTasksResponse>("/tasks/view-my-tasks", {}, token),
};
