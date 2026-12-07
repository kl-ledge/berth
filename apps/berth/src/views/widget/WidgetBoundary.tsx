import { Component, type ReactNode } from "react";

/** Props of {@link WidgetBoundary}. */
interface Props {
  /** What to show once the widget under the boundary has thrown. */
  fallback: ReactNode;
  /** The widget; its `select` and render run under the boundary. */
  children: ReactNode;
}

/**
 * Catches whatever a widget throws while it renders and shows `fallback` in its
 * place, so the tile frame (and with it the tile menu) stays alive.
 */
export class WidgetBoundary extends Component<Props, { failed: boolean }> {
  override state = { failed: false };

  /** Marks the boundary failed. */
  static getDerivedStateFromError(): { failed: boolean } {
    return { failed: true };
  }

  override componentDidCatch(error: unknown): void {
    console.error("widget failed", error);
  }

  override render(): ReactNode {
    return this.state.failed ? this.props.fallback : this.props.children;
  }
}
