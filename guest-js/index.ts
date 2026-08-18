import { invoke } from "@tauri-apps/api/core";

export type BarStyle = "light" | "dark";
export type Orientation = "portrait" | "landscape" | "auto";

export class SystemUI {
  static async setStatusBarStyle(style: BarStyle): Promise<boolean> {
    return await invoke<boolean>("plugin:system-ui|set_status_bar_style", { style });
  }

  static async setStatusBarVisible(visible: boolean): Promise<boolean> {
    return await invoke<boolean>("plugin:system-ui|set_status_bar_visible", { visible });
  }

  static async setNavigationBarStyle(style: BarStyle): Promise<boolean> {
    return await invoke<boolean>("plugin:system-ui|set_navigation_bar_style", { style });
  }

  static async setHomeIndicatorAutoHidden(hidden: boolean): Promise<boolean> {
    return await invoke<boolean>("plugin:system-ui|set_home_indicator_auto_hidden", { hidden });
  }

  static async setEdgeToEdge(enabled: boolean): Promise<boolean> {
    return await invoke<boolean>("plugin:system-ui|set_edge_to_edge", { enabled });
  }

  static async setImmersiveMode(enabled: boolean): Promise<boolean> {
    return await invoke<boolean>("plugin:system-ui|set_immersive_mode", { enabled });
  }

  static async setOrientation(orientation: Orientation): Promise<boolean> {
    return await invoke<boolean>("plugin:system-ui|set_orientation", { orientation });
  }
}
