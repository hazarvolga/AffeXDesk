import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { ConfirmDialog } from "./ConfirmDialog";

const base = {
  open: true,
  title: "Kalıcı Sil",
  description: "Geri alınamaz.",
  confirmLabel: "Evet, Sil",
  onCancel: () => undefined,
};

describe("ConfirmDialog", () => {
  it("calls onConfirm when the confirm button is pressed", () => {
    const onConfirm = vi.fn();
    render(<ConfirmDialog {...base} onConfirm={onConfirm} />);
    fireEvent.click(screen.getByRole("button", { name: "Evet, Sil" }));
    expect(onConfirm).toHaveBeenCalledTimes(1);
  });

  it("ignores the confirm button while confirmDisabled is set (a fast second click must not confirm)", () => {
    const onConfirm = vi.fn();
    render(<ConfirmDialog {...base} confirmDisabled onConfirm={onConfirm} />);
    const button = screen.getByRole("button", { name: "Evet, Sil" });
    expect(button).toBeDisabled();
    fireEvent.click(button);
    fireEvent.click(button);
    expect(onConfirm).not.toHaveBeenCalled();
  });

  it("ignores the confirm button while busy", () => {
    const onConfirm = vi.fn();
    render(<ConfirmDialog {...base} busy onConfirm={onConfirm} />);
    fireEvent.click(screen.getByRole("button", { name: /Evet, Sil|İşleniyor/ }));
    expect(onConfirm).not.toHaveBeenCalled();
  });
});
