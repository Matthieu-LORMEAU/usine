import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { Notes } from './notes';

describe('Notes', () => {
  let backend: HttpTestingController;

  beforeEach(() => {
    TestBed.configureTestingModule({
      imports: [Notes],
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    backend = TestBed.inject(HttpTestingController);
  });

  async function render(existing: { id: string; title: string }[]) {
    const fixture = TestBed.createComponent(Notes);
    backend.expectOne((r) => r.method === 'GET' && r.url === '/api/notes').flush(existing);
    await fixture.whenStable();
    const page = fixture.nativeElement as HTMLElement;
    return {
      fixture,
      page,
      items: () => [...page.querySelectorAll('li')].map((li) => li.textContent?.trim()),
    };
  }

  it('lists the existing notes', async () => {
    const { items } = await render([{ id: '1', title: 'Groceries' }]);
    expect(items()).toEqual(['Groceries']);
  });

  it('adds a new note at the top and empties the field', async () => {
    const { fixture, page, items } = await render([{ id: '1', title: 'Groceries' }]);
    const input = page.querySelector('input') as HTMLInputElement;
    input.value = 'Call Ada';
    page.querySelector('form')?.dispatchEvent(new Event('submit'));
    const post = backend.expectOne((r) => r.method === 'POST' && r.url === '/api/notes');
    expect(post.request.body).toEqual({ title: 'Call Ada' });
    post.flush({ id: '2', title: 'Call Ada' });
    await fixture.whenStable();
    expect(items()).toEqual(['Call Ada', 'Groceries']);
    expect(input.value).toBe('');
  });
});
