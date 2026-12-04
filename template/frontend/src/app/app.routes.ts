import { Routes } from '@angular/router';

export const routes: Routes = [
  { path: '', loadComponent: () => import('./notes/notes').then((m) => m.Notes) }, // example: notes
];
