import { en } from './en';
import { vi } from './vi';
import type { Dictionary, Locale } from './types';

export type { Dictionary, Locale };

export function getDictionary(locale: Locale): Dictionary {
  return locale === 'vi' ? vi : en;
}
