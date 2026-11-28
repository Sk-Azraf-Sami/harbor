import type { Folder } from '@harbor/bindings';

import { call } from './client';

export const listFolders = () =>
  call<Folder[]>('list_folders', {}, () => [
    { id: 1, name: 'Shop' },
    { id: 2, name: 'Hobby' },
  ]);

export const createFolder = (name: string) =>
  call<Folder>('create_folder', { name }, () => ({ id: Date.now(), name: name.trim() }));

export const renameFolder = (id: number, name: string) => call<void>('rename_folder', { id, name }, () => undefined);

export const deleteFolder = (id: number) => call<void>('delete_folder', { id }, () => undefined);

export const moveSession = (id: string, folder: number | null) =>
  call<void>('move_session', { id, folder }, () => undefined);
