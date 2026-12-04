import { Component, inject } from '@angular/core';
import { MatToolbar } from '@angular/material/toolbar';
import { RouterOutlet } from '@angular/router';
import { Errors } from './errors';

@Component({
  imports: [MatToolbar, RouterOutlet],
  selector: 'app-root',
  styleUrl: './app.css',
  templateUrl: './app.html',
})
export class App {
  protected readonly title = '__PROJECT_NAME__';
  protected readonly errors = inject(Errors);
}
