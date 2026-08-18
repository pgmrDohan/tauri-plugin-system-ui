import SwiftRs
import Tauri
import UIKit
import WebKit

class SetStyleArgs: Decodable {
    let style: String
}

class SetVisibleArgs: Decodable {
    let visible: Bool
}

class SetEnabledArgs: Decodable {
    let enabled: Bool
}

class SetHiddenArgs: Decodable {
    let hidden: Bool
}

class SetOrientationArgs: Decodable {
    let orientation: String
}

class SystemUiPlugin: Plugin {
    private var statusBarStyle: UIStatusBarStyle = .default
    private var statusBarHidden: Bool = false
    private var homeIndicatorAutoHidden: Bool = false
    private var supportedOrientations: UIInterfaceOrientationMask = .all

    @objc public func setStatusBarStyle(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(SetStyleArgs.self)
        DispatchQueue.main.async {
            switch args.style {
            case "light":
                self.statusBarStyle = .lightContent
            case "dark":
                self.statusBarStyle = .darkContent
            default:
                invoke.reject("Invalid style: \(args.style)")
                return
            }
            self.updateStatusBarAppearance()
            invoke.resolve(["value": true])
        }
    }

    @objc public func setStatusBarVisible(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(SetVisibleArgs.self)
        DispatchQueue.main.async {
            self.statusBarHidden = !args.visible
            self.updateStatusBarAppearance()
            invoke.resolve(["value": true])
        }
    }

    @objc public func setNavigationBarStyle(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(SetStyleArgs.self)
        DispatchQueue.main.async {
            // No navigation bar on iOS — no-op
            invoke.resolve(["value": true])
        }
    }

    @objc public func setHomeIndicatorAutoHidden(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(SetHiddenArgs.self)
        DispatchQueue.main.async {
            self.homeIndicatorAutoHidden = args.hidden
            self.updateHomeIndicator()
            invoke.resolve(["value": true])
        }
    }

    @objc public func setEdgeToEdge(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(SetEnabledArgs.self)
        DispatchQueue.main.async {
            if let viewController = self.getViewController() {
                if args.enabled {
                    viewController.edgesForExtendedLayout = .all
                } else {
                    viewController.edgesForExtendedLayout = []
                }
            }
            invoke.resolve(["value": true])
        }
    }

    @objc public func setImmersiveMode(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(SetEnabledArgs.self)
        DispatchQueue.main.async {
            self.statusBarHidden = args.enabled
            self.homeIndicatorAutoHidden = args.enabled
            self.updateStatusBarAppearance()
            self.updateHomeIndicator()
            invoke.resolve(["value": true])
        }
    }

    @objc public func setOrientation(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(SetOrientationArgs.self)
        DispatchQueue.main.async {
            switch args.orientation {
            case "portrait":
                self.supportedOrientations = .portrait
            case "landscape":
                self.supportedOrientations = .landscape
            case "auto":
                self.supportedOrientations = .all
            default:
                invoke.reject("Invalid orientation: \(args.orientation)")
                return
            }
            self.updateOrientation()
            invoke.resolve(["value": true])
        }
    }

    // MARK: - Private Helpers

    private func getViewController() -> UIViewController? {
        return UIApplication.shared.connectedScenes
            .compactMap { $0 as? UIWindowScene }
            .first?.windows.first?.rootViewController
    }

    private func updateStatusBarAppearance() {
        getViewController()?.setNeedsStatusBarAppearanceUpdate()
    }

    private func updateHomeIndicator() {
        getViewController()?.setNeedsUpdateOfHomeIndicatorAutoHidden()
    }

    private func updateOrientation() {
        if #available(iOS 16.0, *) {
            guard let scene = UIApplication.shared.connectedScenes.first as? UIWindowScene else { return }
            let geometryPreferences = UIWindowScene.GeometryPreferences.iOS(
                interfaceOrientations: supportedOrientations
            )
            scene.requestGeometryUpdate(geometryPreferences)
        } else {
            UIDevice.current.setValue(
                orientationValue(), forKey: "orientation"
            )
        }
    }

    private func orientationValue() -> Int {
        if supportedOrientations == .portrait {
            return UIInterfaceOrientation.portrait.rawValue
        } else if supportedOrientations == .landscape {
            return UIInterfaceOrientation.landscapeRight.rawValue
        }
        return UIInterfaceOrientation.unknown.rawValue
    }
}

@_cdecl("init_plugin_system_ui")
func initPlugin() -> Plugin {
    return SystemUiPlugin()
}
