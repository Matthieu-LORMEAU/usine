import { HttpErrorResponse, HttpInterceptorFn } from '@angular/common/http';
import { Injectable, inject, signal } from '@angular/core';
import { tap } from 'rxjs';

/** The message of the last failed API call, shown by the app shell. */
@Injectable({ providedIn: 'root' })
export class Errors {
  readonly message = signal<string | null>(null);

  show(error: unknown): void {
    this.message.set(problemDetail(error) ?? 'Something went wrong. Please try again.');
  }

  clear(): void {
    this.message.set(null);
  }
}

/** Every API error is RFC 9457 Problem Details: its `detail` is safe to show to the user. */
export const problemInterceptor: HttpInterceptorFn = (request, next) => {
  const errors = inject(Errors);
  errors.clear();
  return next(request).pipe(tap({ error: (error: unknown) => errors.show(error) }));
};

function problemDetail(error: unknown): string | null {
  if (!(error instanceof HttpErrorResponse)) return null;
  const body: unknown = typeof error.error === 'string' ? parseJson(error.error) : error.error;
  if (typeof body === 'object' && body !== null && 'detail' in body) {
    return typeof body.detail === 'string' ? body.detail : null;
  }
  return null;
}

function parseJson(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}
