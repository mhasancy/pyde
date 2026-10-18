import {
  BirdIcon,
  ChartNoAxesColumnIcon,
  DatabaseIcon,
  FolderIcon,
  KeyboardIcon,
  LayersIcon,
  LightbulbIcon,
  ListTreeIcon,
  OctagonAlertIcon,
  SearchIcon,
  StickyNoteIcon,
  VariableIcon,
  WorkflowIcon,
} from "lucide-react";
import type { ViewDef } from "./hint";

/** Thonny's View list, mapped to what each view is called here. */
export const VIEW_DEFS: ViewDef[] = [
  { id: "assistant", label: "Assistant", icon: LightbulbIcon },
  { id: "birdseye", label: "Bird's eye trace", icon: BirdIcon },
  { id: "files", label: "Files", icon: FolderIcon },
  { id: "heap", label: "Heap", icon: DatabaseIcon },
  { id: "inspector", label: "Object inspector", icon: SearchIcon },
  { id: "notes", label: "Notes", icon: StickyNoteIcon },
  { id: "outline", label: "Outline", icon: ListTreeIcon },
  { id: "tree", label: "Program tree", icon: WorkflowIcon },
  { id: "stack", label: "Stack", icon: LayersIcon },
  { id: "exception", label: "Exception", icon: OctagonAlertIcon },
  { id: "variables", label: "Variables", icon: VariableIcon },
  { id: "args", label: "Program arguments", icon: KeyboardIcon },
  { id: "plotter", label: "Plotter", icon: ChartNoAxesColumnIcon },
];
