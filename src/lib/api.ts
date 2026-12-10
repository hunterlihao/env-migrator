import { invoke } from "@tauri-apps/api/core";
import type {
  BundleInfo,
  CatalogItem,
  CreateRequest,
  InspectResult,
  RestoreReport,
  RestoreRequest,
  SensitiveHit,
} from "./types";

export const listCatalog = () => invoke<CatalogItem[]>("list_catalog");

export const scanSensitive = (selectedIds: string[], customDirs: string[]) =>
  invoke<SensitiveHit[]>("scan_sensitive", { selectedIds, customDirs });

export const createBundle = (req: CreateRequest) =>
  invoke<BundleInfo>("create_bundle", { req });

export const inspectBundle = (path: string, passphrase: string) =>
  invoke<InspectResult>("inspect_bundle", { path, passphrase });

export const restoreBundle = (req: RestoreRequest) =>
  invoke<RestoreReport>("restore_bundle", { req });

export const isElevated = () => invoke<boolean>("is_elevated");

export const defaultOutputPath = () => invoke<string>("default_output_path");
