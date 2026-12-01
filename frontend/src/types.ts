export type UserRole = "admin" | "staff";
export type TaskPriority = "low" | "medium" | "high";
export type TaskStatus = "todo" | "in_progress" | "done";

export interface UserView {
  email: string;
  role: UserRole;
}

export interface Session {
  token: string;
  email: string;
  role: UserRole;
}

export interface Task {
  id: string;
  title: string;
  description: string;
  status: TaskStatus;
  priority: TaskPriority;
  created_by_id: string;
  assigned_to_id: string | null;
  assigned_to: string | null;
  created_at: string;
  updated_at: string;
}

export interface SeedResponse {
  admin_email: string;
  staff_email: string;
  default_password: string;
}

export interface LoginResponse {
  message: string;
  login_challenge_id: string;
}

export interface EmailLogResponse {
  recipient: string;
  subject: string;
  body: string;
  created_at: string;
}

export interface VerifyResponse {
  access_token: string;
  token_type: string;
  expires_in: number;
  user: UserView;
}

export interface CreateTaskResponse {
  id: string;
  message: string;
  task: Task;
}

export interface TaskListResponse {
  tasks: Task[];
}

export interface AssignResponse {
  message: string;
  assigned_count: number;
  assignee_email: string;
}

export interface MyTasksResponse {
  user: UserView;
  tasks: Task[];
  summary: {
    total_assigned_tasks: number;
  };
  cache: {
    hit: boolean;
  };
}

export interface Notice {
  kind: "success" | "error";
  text: string;
}
