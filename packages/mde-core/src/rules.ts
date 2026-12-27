import rules from '../rules/documentary.rules.json' with { type: 'json' };

export type ProfileName = keyof typeof rules.profiles;
export interface Profile { editorial: number[]; media: number[]; actor: number[] | null; max3d: number }
export const RULES = rules;
export const profileOf = (name: ProfileName): Profile => rules.profiles[name];
