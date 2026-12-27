export type Severity = 'error' | 'warn';
export type Category = 'structure' | 'time' | 'spatial' | 'media' | 'narrative' | 'visual';

export interface Diagnostic {
  /** `MDE8_QA_…` codes come from the pictures (mde-qa), the others from the project. */
  code: DiagnosticCode | `MDE8_QA_${string}`;
  severity: Severity;
  category: Category;
  sceneKey?: string;
  objectKey?: string;
  propertyPath?: string;
  rootCause: string;
  measured?: Record<string, number | string>;
  suggestedFix: string;
}

/** Every code the core can emit, with its category and severity. Tests require one invalid example per code. */
export const CODES = {
  MDE8_INVALID_FIELD: ['structure', 'error'],
  MDE8_UNKNOWN_FIELD: ['structure', 'error'],
  MDE8_RAW_COLOR: ['structure', 'error'],
  MDE8_PLACEHOLDER: ['structure', 'error'],
  MDE8_DUPLICATE_KEY: ['structure', 'error'],
  MDE8_CHART_MISSING_SOURCE: ['structure', 'error'],
  MDE8_CHART_TOO_FEW_VALUES: ['structure', 'error'],
  MDE8_BALANCE_NEEDS_TWO: ['structure', 'error'],
  MDE8_DONUT_OVER_100: ['structure', 'error'],
  MDE8_QUOTE_MISSING_SOURCE: ['structure', 'error'],
  MDE8_NUMBER_WITHOUT_SOURCE: ['structure', 'warn'],
  MDE8_LINK_UNKNOWN_NODE: ['structure', 'error'],
  MDE8_SUBJECT_UNKNOWN: ['structure', 'error'],
  MDE8_SUBJECT_NOT_VISIBLE: ['structure', 'error'],
  MDE8_SHAREDKEY_UNPAIRED: ['structure', 'error'],
  MDE8_SHAREDKEY_PAIR_UNSUPPORTED: ['structure', 'error'],
  MDE8_CARRIER_WITHOUT_SHAREDKEY: ['structure', 'error'],
  MDE8_EXIT_MOTION_MISSING: ['structure', 'error'],
  MDE8_ANCHOR_OVERLAP: ['structure', 'error'],
  MDE8_ANCHOR_PLACE: ['structure', 'error'],
  MDE8_ACTOR_UNAVAILABLE: ['structure', 'error'],
  MDE8_ASSET_UNKNOWN: ['media', 'error'],
  MDE8_ASSET_FILE_MISSING: ['media', 'error'],
  MDE8_ASSET_UNUSED: ['media', 'error'],
  MDE8_MEDIA_LICENSE_MISSING: ['media', 'error'],
  MDE8_MEDIA_CHANGED: ['media', 'error'],
  MDE8_MEDIA_SUBJECT_MISMATCH: ['media', 'error'],
  MDE8_MEDIA_LOGO: ['media', 'error'],
  MDE8_MEDIA_UNVERIFIED: ['media', 'warn'],
  MDE8_MEDIA_TOO_SHORT: ['media', 'error'],
  MDE8_GENERATED_AS_REAL: ['media', 'error'],
  MDE8_TRANSCRIPT_INVALID: ['time', 'error'],
  MDE8_SAY_MISMATCH: ['time', 'error'],
  MDE8_NARRATION_NOT_COVERED: ['time', 'error'],
  MDE8_WORD_NOT_FOUND: ['time', 'error'],
  MDE8_WORD_AMBIGUOUS: ['time', 'error'],
  MDE8_ANCHOR_LOW_CONFIDENCE: ['time', 'error'],
  MDE8_BEAT_DURATION: ['time', 'error'],
  MDE8_RESOURCE_PEAK: ['time', 'error'],
  MDE8_TEXT_OUT_OF_SAFE_AREA: ['spatial', 'error'],
  MDE8_TITLE_WIDOW: ['spatial', 'warn'],
  MDE8_COLLISION: ['spatial', 'error'],
  MDE8_FRAMING_IMPOSSIBLE: ['spatial', 'error'],
  MDE8_TEXT_CUT_BY_CAMERA: ['spatial', 'warn'],
  MDE8_LINT_3D_SHARE: ['narrative', 'error'],
  MDE8_LINT_3D_SHOT_TOO_LONG: ['narrative', 'error'],
  MDE8_LINT_3D_NO_PURPOSE: ['narrative', 'error'],
  MDE8_LINT_3D_DATA_WITHOUT_2D: ['narrative', 'error'],
  MDE8_LINT_EDITORIAL_SHARE: ['narrative', 'warn'],
  MDE8_LINT_MEDIA_SHARE: ['narrative', 'warn'],
  MDE8_LINT_MEDIA_TOO_LOW: ['narrative', 'error'],
  MDE8_LINT_ACTOR_SHARE: ['narrative', 'warn'],
  MDE8_LINT_REPEATED_COMPOSITION: ['narrative', 'error'],
  MDE8_LINT_DOMINANT_KIND: ['narrative', 'warn'],
  MDE8_LINT_STATIC_SHOT: ['narrative', 'error'],
  MDE8_LINT_BREATH_TOO_FREQUENT: ['narrative', 'error'],
  MDE8_LINT_UNMOTIVATED_CAMERA: ['narrative', 'error'],
  MDE8_LINT_CAMERA_OSCILLATION: ['narrative', 'error'],
  MDE9_STAGING_IN_V8: ['structure', 'error'],
  MDE9_DECOR_UNKNOWN: ['media', 'error'],
  MDE9_PLANS_OUTDATED: ['media', 'error'],
  MDE9_LINT_REPEATED_TRANSITION: ['narrative', 'error'],
  MDE8_LINT_UNLINKED_SCENES: ['narrative', 'warn'],
} as const satisfies Record<string, readonly [Category, Severity]>;

export type DiagnosticCode = keyof typeof CODES;

export type DiagnosticInput = Omit<Diagnostic, 'code' | 'severity' | 'category'>;

export class Diagnostics {
  readonly items: Diagnostic[] = [];
  add(code: DiagnosticCode, input: DiagnosticInput): void {
    const [category, severity] = CODES[code];
    this.items.push({ code, severity, category, ...input });
  }
  get ok(): boolean {
    return !this.items.some((d) => d.severity === 'error');
  }
}
