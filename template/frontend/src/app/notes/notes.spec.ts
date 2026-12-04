import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { Notes } from './notes';

interface Note {
  id: string;
  title: string;
}

const notes = (count: number, from = 0): Note[] =>
  Array.from({ length: count }, (_, i) => ({ id: `${from + i}`, title: `Note ${from + i}` }));

describe('Notes', () => {
  let backend: HttpTestingController;

  beforeEach(() => {
    TestBed.configureTestingModule({
      imports: [Notes],
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    backend = TestBed.inject(HttpTestingController);
  });

  function expectList(before: string | null) {
    return backend.expectOne(
      (r) => r.method === 'GET' && r.url === '/api/notes' && r.params.get('before') === before,
    );
  }

  async function render(existing: Note[]) {
    const fixture = TestBed.createComponent(Notes);
    expectList(null).flush(existing);
    await fixture.whenStable();
    const page = fixture.nativeElement as HTMLElement;
    return {
      fixture,
      page,
      items: () => [...page.querySelectorAll('li')].map((li) => li.textContent?.trim()),
      button: (name: string) =>
        [...page.querySelectorAll('button')].find((b) => b.textContent?.trim() === name),
    };
  }

  it('lists the existing notes', async () => {
    const { items } = await render([{ id: '1', title: 'Groceries' }]);
    expect(items()).toEqual(['Groceries']);
  });

  it('adds a new note at the top and empties the field', async () => {
    const { fixture, page, items, button } = await render([{ id: '1', title: 'Groceries' }]);
    const input = page.querySelector('input') as HTMLInputElement;
    input.value = 'Call Ada';
    input.dispatchEvent(new Event('input'));
    page.querySelector('form')?.dispatchEvent(new Event('submit'));
    await fixture.whenStable();
    expect(button('Add')?.disabled).toBe(true);
    const post = backend.expectOne((r) => r.method === 'POST' && r.url === '/api/notes');
    expect(post.request.body).toEqual({ title: 'Call Ada' });
    post.flush({ id: '2', title: 'Call Ada' });
    await vi.waitFor(() => expect(items()).toEqual(['Call Ada', 'Groceries']));
    expect(input.value).toBe('');
    expect(button('Add')?.disabled).toBe(false);
  });

  it('loads older notes after the last one shown', async () => {
    const { fixture, items, button } = await render(notes(20));
    button('Load more')?.click();
    expectList('19').flush(notes(1, 20));
    await fixture.whenStable();
    expect(items()).toHaveLength(21);
    expect(button('Load more')).toBeUndefined();
  });
});
