/**
 * Topmost-overlay LIFO focus stack (JWD-087, NFR-006, DIAG-G16).
 * Ensures nested modals/drawers delegate Escape strictly to the topmost overlay.
 */
export interface OverlayEntry {
  id: string;
  onClose: () => void;
}

export class OverlayStack {
  private readonly stack: OverlayEntry[] = [];

  push(entry: OverlayEntry): () => void {
    this.remove(entry.id);
    this.stack.push(entry);
    return () => this.remove(entry.id);
  }

  remove(id: string): void {
    const idx = this.stack.findIndex((item) => item.id === id);
    if (idx !== -1) {
      this.stack.splice(idx, 1);
    }
  }

  isTopmost(id: string): boolean {
    return this.stack.length > 0 && this.stack[this.stack.length - 1]?.id === id;
  }

  size(): number {
    return this.stack.length;
  }

  handleEscape(): boolean {
    const top = this.stack[this.stack.length - 1];
    if (!top) return false;
    top.onClose();
    return true;
  }
}

export const sharedOverlayStack = new OverlayStack();
