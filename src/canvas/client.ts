import { httpFetch, type FetchLike } from "../platform/http";

/** Raw Canvas shapes (only the fields we use). */
export interface CanvasUser {
  id: number;
  name: string;
}
export interface CanvasCourse {
  id: number;
  name: string;
  course_code: string;
  syllabus_body?: string | null;
}
export interface CanvasAssignment {
  id: number;
  name: string;
  description: string | null;
  due_at: string | null;
  points_possible: number | null;
  html_url: string;
  submission_types?: string[];
  is_quiz_assignment?: boolean;
  submission?: { workflow_state?: string; submitted_at?: string | null } | null;
}
export interface CanvasFile {
  id: number;
  display_name: string;
  url: string;
  content_type?: string;
}
export interface CanvasModuleItem {
  id: number;
  title: string;
  type: string;
  html_url?: string;
  external_url?: string;
}
export interface CanvasModule {
  id: number;
  name: string;
  items?: CanvasModuleItem[];
}

export class CanvasError extends Error {
  constructor(
    public status: number,
    message: string,
  ) {
    super(message);
  }
}

/** "canvas.myschool.edu/" -> "https://canvas.myschool.edu" */
export function normalizeBaseUrl(input: string): string {
  let s = input.trim().replace(/\/+$/, "");
  if (!/^https?:\/\//i.test(s)) s = `https://${s}`;
  return s.replace(/\/api\/v1$/, "");
}

/** Extract rel="next" URL from a Canvas Link header. */
export function parseNextLink(header: string | null): string | null {
  if (!header) return null;
  for (const part of header.split(",")) {
    const m = part.match(/<([^>]+)>\s*;\s*rel="?next"?/);
    if (m) return m[1];
  }
  return null;
}

export class CanvasClient {
  readonly baseUrl: string;

  constructor(
    baseUrl: string,
    private token: string,
    private fetchImpl: FetchLike = httpFetch,
  ) {
    this.baseUrl = normalizeBaseUrl(baseUrl);
  }

  private url(path: string): string {
    const sep = path.includes("?") ? "&" : "?";
    return `${this.baseUrl}/api/v1/${path}${sep}per_page=100`;
  }

  private async request(url: string): Promise<Response> {
    const res = await this.fetchImpl(url, { headers: { Authorization: `Bearer ${this.token}` } });
    if (!res.ok) {
      const body = await res.text().catch(() => "");
      const hint =
        res.status === 401 ? " (token invalid or expired)" : res.status === 403 ? " (not allowed for this course)" : "";
      throw new CanvasError(res.status, `Canvas ${res.status}${hint}: ${body.slice(0, 200)}`);
    }
    return res;
  }

  private async getOne<T>(path: string): Promise<T> {
    return (await this.request(this.url(path))).json() as Promise<T>;
  }

  /** GET with Link-header pagination. */
  async getAll<T>(path: string): Promise<T[]> {
    const out: T[] = [];
    let next: string | null = this.url(path);
    let guard = 0;
    while (next && guard++ < 50) {
      const res = await this.request(next);
      out.push(...((await res.json()) as T[]));
      next = parseNextLink(res.headers.get("link"));
    }
    return out;
  }

  self = () => this.getOne<CanvasUser>("users/self");
  courses = () => this.getAll<CanvasCourse>("courses?enrollment_state=active&include[]=syllabus_body");
  assignments = (courseId: number) =>
    this.getAll<CanvasAssignment>(`courses/${courseId}/assignments?include[]=submission&order_by=due_at`);
  files = (courseId: number) => this.getAll<CanvasFile>(`courses/${courseId}/files`);
  modules = (courseId: number) => this.getAll<CanvasModule>(`courses/${courseId}/modules?include[]=items`);

  fileHtmlUrl = (courseId: number, fileId: number) => `${this.baseUrl}/courses/${courseId}/files/${fileId}`;
  courseHtmlUrl = (courseId: number) => `${this.baseUrl}/courses/${courseId}`;

  /** Download a file's bytes (file.url already carries a verifier; the bearer token covers the rest). */
  async download(url: string): Promise<ArrayBuffer> {
    return (await this.request(url)).arrayBuffer();
  }
}
