export type Progress = { seconds: number; tokens: number }

declare module 'claude-code' {
  interface PluginState {
    powerline: { bar: string; progress: Progress | null }
  }
}
