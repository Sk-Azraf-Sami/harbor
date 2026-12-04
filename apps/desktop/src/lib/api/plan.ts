import type { PlanSetup, PlanStatus } from '@harbor/bindings';

import { call } from './client';

const now = () => Math.floor(Date.now() / 1000);

export const getPlanStatus = () =>
  call<PlanStatus>('get_plan_status', {}, () => ({
    windows: [
      { name: 'five_hour', usedPercent: 62, resetsAt: now() + 2 * 3600 + 600 },
      { name: 'seven_day', usedPercent: 31, resetsAt: now() + 3 * 86_400 },
    ],
    updatedUnix: now() - 20,
    contexts: [{ sessionId: 's3', size: 1_000_000, usedPercent: 7.6, updatedUnix: now() - 20 }],
  }));

let sampleOn = false;

export const getPlanSetup = () =>
  call<PlanSetup>('get_plan_setup', {}, () => ({
    enabled: sampleOn,
    current: sampleOn ? "'/usr/bin/harbor' statusline --sh 'bash ~/.claude/statusline.sh'" : 'bash ~/.claude/statusline.sh',
    proposed: "'/usr/bin/harbor' statusline --sh 'bash ~/.claude/statusline.sh'",
    settingsFile: '/home/me/.claude/settings.json',
  }));

export const setPlanSetup = (enabled: boolean) =>
  call<void>('set_plan_setup', { enabled }, () => {
    sampleOn = enabled;
  });
