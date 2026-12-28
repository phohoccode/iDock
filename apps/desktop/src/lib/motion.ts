import type { Transition } from "motion/react";

/** Tactile Apple button & switch spring */
export const SPRING_SNAPPY: Transition = {
  type: "spring",
  stiffness: 520,
  damping: 36,
  mass: 0.75,
};

/** Dynamic Island pill morphing spring */
export const SPRING_ISLAND: Transition = {
  type: "spring",
  stiffness: 430,
  damping: 33,
  mass: 0.85,
};

/** Apple segmented control & floating tab pill glide */
export const SPRING_PILL: Transition = {
  type: "spring",
  stiffness: 460,
  damping: 34,
  mass: 0.8,
};

/** View & modal smooth spring */
export const SPRING_SMOOTH: Transition = {
  type: "spring",
  stiffness: 340,
  damping: 32,
  mass: 0.9,
};

/** Quick subtle opacity/scale ease for modals and cards */
export const EASE_APPLE: Transition = {
  duration: 0.22,
  ease: [0.22, 1, 0.36, 1],
};
