import { Component, inject, signal } from '@angular/core';
import { FormField, form, maxLength, required, submit } from '@angular/forms/signals';
import { MatButton } from '@angular/material/button';
import { MatFormField, MatLabel } from '@angular/material/form-field';
import { MatInput } from '@angular/material/input';
import { Api } from '../api/api';
import { createNote } from '../api/fn/notes/create-note';
import { listNotes } from '../api/fn/notes/list-notes';
import { Note } from '../api/models/note';

const PAGE_SIZE = 20;

@Component({
  selector: 'app-notes',
  imports: [FormField, MatButton, MatFormField, MatInput, MatLabel],
  templateUrl: './notes.html',
})
export class Notes {
  private readonly api = inject(Api);
  protected readonly notes = signal<Note[]>([]);
  protected readonly hasMore = signal(false);
  protected readonly loading = signal(false);
  protected readonly newNote = form(signal({ title: '' }), (note) => {
    required(note.title);
    maxLength(note.title, 200);
  });

  constructor() {
    void this.loadMore();
  }

  protected async add(): Promise<void> {
    await submit(this.newNote, async (note) => {
      try {
        const created = await this.api.invoke(createNote, { body: note().value() });
        this.notes.update((notes) => [created, ...notes]);
        note().reset({ title: '' });
      } catch {
        // The problem interceptor already shows the error to the user.
      }
      return undefined;
    });
  }

  /** Pages by "older than the last note shown", the way the API pages. */
  protected async loadMore(): Promise<void> {
    this.loading.set(true);
    try {
      const page = await this.api.invoke(listNotes, {
        before: this.notes().at(-1)?.id,
        limit: PAGE_SIZE,
      });
      this.notes.update((notes) => [...notes, ...page]);
      this.hasMore.set(page.length === PAGE_SIZE);
    } catch {
      // The problem interceptor already shows the error to the user.
    } finally {
      this.loading.set(false);
    }
  }
}
