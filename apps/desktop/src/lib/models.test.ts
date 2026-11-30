import { describe, expect, it } from 'vitest';

import { BUILT_IN, modelChoices, modelName, modelProblem } from './models';

describe('models', () => {
  it('names a model from its id', () => {
    expect(modelName('claude-opus-4-7')).toBe('Opus 4.7');
    expect(modelName('claude-sonnet-4-20250514')).toBe('Sonnet 4');
    expect(modelName('claude-haiku-4-5-20251001')).toBe('Haiku 4.5');
    expect(modelName('something-else')).toBe('something-else');
  });

  it('adds models from sessions once, and a typed one that is not listed', () => {
    const list = modelChoices(['claude-opus-4-7', 'claude-opus-4-7', 'claude-fable-5-2', '<synthetic>', ''], 'my-model');
    expect(list.length).toBe(BUILT_IN.length + 2);
    expect(list.at(-2)).toMatchObject({ value: 'claude-opus-4-7', group: 'Used in your sessions' });
    expect(list.at(-1)).toMatchObject({ value: 'my-model', label: 'my-model' });
  });

  it('checks a typed model name', () => {
    expect(modelProblem('')).toBeNull();
    expect(modelProblem('claude-opus-5-5[1m]')).toBeNull();
    expect(modelProblem('--dangerous')).not.toBeNull();
    expect(modelProblem('two words')).not.toBeNull();
  });
});
