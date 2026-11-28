import { mount } from 'svelte';

import '@harbor/tokens/tokens.css';
import './styles/reset.css';
import App from './app/App.svelte';

export default mount(App, { target: document.getElementById('app')! });
