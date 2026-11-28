import type { Session } from '@harbor/bindings';
import { invoke } from '@tauri-apps/api/core';

export const listSessions = () => invoke<Session[]>('list_sessions');
