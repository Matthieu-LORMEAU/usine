import { Component, inject, signal } from '@angular/core';
import { Api } from '../api/api';
import { createNote } from '../api/fn/notes/create-note';
import { listNotes } from '../api/fn/notes/list-notes';
import { Note } from '../api/models/note';

@Component({
  selector: 'app-notes',
  templateUrl: './notes.html',
})
export class Notes {
  private readonly api = inject(Api);
  protected readonly notes = signal<Note[]>([]);

  constructor() {
    void this.load();
  }

  protected async add(input: HTMLInputElement): Promise<void> {
    try {
      const note = await this.api.invoke(createNote, { body: { title: input.value } });
      this.notes.update((notes) => [note, ...notes]);
      input.value = '';
    } catch {
      // The problem interceptor already shows the error to the user.
    }
  }

  private async load(): Promise<void> {
    try {
      this.notes.set(await this.api.invoke(listNotes, {}));
    } catch {
      // The problem interceptor already shows the error to the user.
    }
  }
}
