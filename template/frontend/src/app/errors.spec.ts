import { HttpClient, provideHttpClient, withInterceptors } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { firstValueFrom } from 'rxjs';
import { Errors, problemInterceptor } from './errors';

describe('problemInterceptor', () => {
  let http: HttpClient;
  let backend: HttpTestingController;
  let errors: Errors;

  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [
        provideHttpClient(withInterceptors([problemInterceptor])),
        provideHttpClientTesting(),
      ],
    });
    http = TestBed.inject(HttpClient);
    backend = TestBed.inject(HttpTestingController);
    errors = TestBed.inject(Errors);
  });

  async function fail(body: object | string, status: number): Promise<void> {
    const call = firstValueFrom(http.get('/api/thing')).catch(() => undefined);
    backend.expectOne('/api/thing').flush(body, { status, statusText: 'Error' });
    await call;
  }

  it('shows the detail of a Problem Details error', async () => {
    await fail({ status: 409, title: 'Conflict', detail: 'Already taken.' }, 409);
    expect(errors.message()).toBe('Already taken.');
  });

  it('shows a generic message when the error has no detail', async () => {
    await fail('upstream timeout', 504);
    expect(errors.message()).toBe('Something went wrong. Please try again.');
  });

  it('clears the message when the next call starts', async () => {
    await fail({ detail: 'Already taken.' }, 409);
    const call = firstValueFrom(http.get('/api/thing'));
    expect(errors.message()).toBeNull();
    backend.expectOne('/api/thing').flush({});
    await call;
  });
});
