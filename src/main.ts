import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';

const target = document.getElementById('app');
if (!target) {
  throw new Error('Elemento #app não encontrado em index.html');
}

const app = mount(App, { target });

export default app;
