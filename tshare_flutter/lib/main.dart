import 'package:flutter/material.dart';
import 'core/theme/app_theme.dart';
import 'presentation/viewmodels/app_viewmodel.dart';
import 'presentation/viewmodels/server_viewmodel.dart';
import 'presentation/viewmodels/sharing_viewmodel.dart';
import 'presentation/viewmodels/verify_viewmodel.dart';
import 'presentation/views/file_server_view.dart';
import 'presentation/views/file_sharing_view.dart';
import 'presentation/views/home_view.dart';
import 'presentation/views/settings_view.dart';
import 'presentation/views/verify_view.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  runApp(const TShareApp());
}

class TShareApp extends StatelessWidget {
  const TShareApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'TShare - High-Speed Cross-Platform File Sharing',
      debugShowCheckedModeBanner: false,
      theme: AppTheme.darkTheme,
      home: const TShareShell(),
    );
  }
}

class TShareShell extends StatefulWidget {
  const TShareShell({super.key});

  @override
  State<TShareShell> createState() => _TShareShellState();
}

class _TShareShellState extends State<TShareShell> {
  late final AppViewModel _appVm;
  late final SharingViewModel _sharingVm;
  late final ServerViewModel _serverVm;
  late final VerifyViewModel _verifyVm;

  @override
  void initState() {
    super.initState();
    _appVm = AppViewModel();
    _sharingVm = SharingViewModel();
    _serverVm = ServerViewModel();
    _verifyVm = VerifyViewModel();
  }

  @override
  void dispose() {
    _appVm.dispose();
    _sharingVm.dispose();
    _serverVm.dispose();
    _verifyVm.dispose();
    super.dispose();
  }

  static const List<Map<String, dynamic>> _navItems = [
    {'label': 'HOME', 'icon': Icons.speed_rounded},
    {'label': 'FILE SHARING', 'icon': Icons.swap_horizontal_circle_outlined},
    {'label': 'FILE SERVER', 'icon': Icons.public_rounded},
    {'label': 'VERIFY', 'icon': Icons.verified_user_rounded},
    {'label': 'SETTINGS', 'icon': Icons.settings_rounded},
  ];

  String _getScreenSubtitle(int index) {
    switch (index) {
      case 0:
        return 'User Insights & Activity Hub';
      case 1:
        return 'Rotary Transmission Console';
      case 2:
        return 'Embedded HTTP LAN Portal';
      case 3:
        return 'Cryptographic Bit-for-Bit Audit';
      case 4:
      default:
        return 'Network & Storage Configuration';
    }
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge([_appVm, _sharingVm, _serverVm, _verifyVm]),
      builder: (context, _) {
        return Scaffold(
          backgroundColor: AppTheme.themeBgDark,
          body: Container(
            decoration: const BoxDecoration(
              gradient: AppTheme.bgGradient,
            ),
            child: SafeArea(
              child: Column(
                children: [
                  // ====================================================
                  // 1. PINNED FLOATING TOP BAR (DevWidgets Architecture)
                  // ====================================================
                  LayoutBuilder(
                    builder: (context, constraints) {
                      final isMobile = constraints.maxWidth < 768;
                      return Container(
                        margin: EdgeInsets.fromLTRB(
                          isMobile ? 12 : 20,
                          isMobile ? 10 : 14,
                          isMobile ? 12 : 20,
                          8,
                        ),
                        padding: EdgeInsets.symmetric(
                          horizontal: isMobile ? 10 : 14,
                          vertical: isMobile ? 8 : 9,
                        ),
                        decoration: BoxDecoration(
                          color: AppTheme.themeTopBarBg,
                          borderRadius: BorderRadius.circular(20),
                          border: Border.all(color: AppTheme.themeTopBarBorder, width: 1.0),
                          boxShadow: const [
                            BoxShadow(
                              color: Color(0x66000000),
                              blurRadius: 16,
                              offset: Offset(0, 4),
                            ),
                          ],
                        ),
                        child: Row(
                          children: [
                            // Brand Identity & Dynamic Subtitle
                            Row(
                              children: [
                                Container(
                                  width: 36,
                                  height: 36,
                                  decoration: BoxDecoration(
                                    color: AppTheme.themeCardBgElevated,
                                    shape: BoxShape.circle,
                                    border: Border.all(color: AppTheme.themeCardBorder, width: 1.2),
                                  ),
                                  child: const Icon(
                                    Icons.bolt_rounded,
                                    color: AppTheme.themeTextPrimary,
                                    size: 20,
                                  ),
                                ),
                                const SizedBox(width: 10),
                                ConstrainedBox(
                                  constraints: const BoxConstraints(maxWidth: 160),
                                  child: Column(
                                    crossAxisAlignment: CrossAxisAlignment.start,
                                    mainAxisSize: MainAxisSize.min,
                                    children: [
                                      const Text(
                                        'TSHARE',
                                        style: TextStyle(
                                          fontSize: 16,
                                          fontWeight: FontWeight.w900,
                                          letterSpacing: 0.5,
                                          color: AppTheme.themeTextPrimary,
                                        ),
                                      ),
                                      if (!isMobile)
                                        Text(
                                          _getScreenSubtitle(_appVm.currentNavIndex),
                                          maxLines: 1,
                                          overflow: TextOverflow.ellipsis,
                                          style: const TextStyle(
                                            fontSize: 10.5,
                                            fontWeight: FontWeight.w500,
                                            color: AppTheme.themeTextSecondary,
                                          ),
                                        ),
                                    ],
                                  ),
                                ),
                              ],
                            ),

                            const SizedBox(width: 14),

                            // Segmented Navigation Pill Switcher
                            Expanded(
                              child: SingleChildScrollView(
                                scrollDirection: Axis.horizontal,
                                physics: const BouncingScrollPhysics(),
                                child: Container(
                                  padding: const EdgeInsets.all(4),
                                  decoration: BoxDecoration(
                                    color: AppTheme.themeInnerBoxBg,
                                    borderRadius: BorderRadius.circular(14),
                                    border: Border.all(color: AppTheme.themeInnerBoxBorder, width: 1),
                                  ),
                                  child: Row(
                                    mainAxisSize: MainAxisSize.min,
                                    children: List.generate(_navItems.length, (index) {
                                      final item = _navItems[index];
                                      final isSelected = _appVm.currentNavIndex == index;

                                      return Padding(
                                        padding: const EdgeInsets.symmetric(horizontal: 2),
                                        child: InkWell(
                                          onTap: () => _appVm.setNavIndex(index),
                                          borderRadius: BorderRadius.circular(10),
                                          child: AnimatedContainer(
                                            duration: const Duration(milliseconds: 180),
                                            padding: const EdgeInsets.symmetric(
                                              horizontal: 10,
                                              vertical: 7,
                                            ),
                                            decoration: BoxDecoration(
                                              color: isSelected
                                                  ? AppTheme.themeCardBgElevated
                                                  : Colors.transparent,
                                              borderRadius: BorderRadius.circular(10),
                                              border: isSelected
                                                  ? Border.all(color: AppTheme.themeCardBorder, width: 1)
                                                  : Border.all(color: Colors.transparent, width: 1),
                                            ),
                                            child: Row(
                                              mainAxisSize: MainAxisSize.min,
                                              children: [
                                                Icon(
                                                  item['icon'] as IconData,
                                                  size: 15,
                                                  color: isSelected
                                                      ? AppTheme.themeTextPrimary
                                                      : AppTheme.themeTextSecondary,
                                                ),
                                                const SizedBox(width: 7),
                                                Text(
                                                  item['label'] as String,
                                                  style: TextStyle(
                                                    fontSize: 12,
                                                    fontWeight: isSelected
                                                        ? FontWeight.w800
                                                        : FontWeight.w600,
                                                    color: isSelected
                                                        ? AppTheme.themeTextPrimary
                                                        : AppTheme.themeTextSecondary,
                                                    letterSpacing: 0.5,
                                                  ),
                                                ),
                                              ],
                                            ),
                                          ),
                                        ),
                                      );
                                    }),
                                  ),
                                ),
                              ),
                            ),

                            const SizedBox(width: 12),

                            // Right Status Mini Badge
                            Container(
                              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                              decoration: BoxDecoration(
                                color: AppTheme.themePillBg,
                                borderRadius: BorderRadius.circular(10),
                                border: Border.all(color: AppTheme.themePillBorder),
                              ),
                              child: Row(
                                mainAxisSize: MainAxisSize.min,
                                children: [
                                  Container(
                                    width: 7,
                                    height: 7,
                                    decoration: BoxDecoration(
                                      shape: BoxShape.circle,
                                      color: _sharingVm.isTransferring
                                          ? AppTheme.themeAccentGreen
                                          : AppTheme.themeTextPrimary,
                                    ),
                                  ),
                                  const SizedBox(width: 7),
                                  Text(
                                    _sharingVm.isTransferring ? 'STREAMING' : 'READY',
                                    style: TextStyle(
                                      fontSize: 10.5,
                                      fontWeight: FontWeight.w800,
                                      letterSpacing: 0.5,
                                      color: _sharingVm.isTransferring
                                          ? AppTheme.themeAccentGreen
                                          : AppTheme.themeTextPrimary,
                                    ),
                                  ),
                                ],
                              ),
                            ),
                          ],
                        ),
                      );
                    },
                  ),

                  // ====================================================
                  // 2. ACTIVE PAGE CONTENT
                  // ====================================================
                  Expanded(
                    child: IndexedStack(
                      index: _appVm.currentNavIndex,
                      children: [
                        HomeView(appVm: _appVm, sharingVm: _sharingVm),
                        FileSharingView(appVm: _appVm, sharingVm: _sharingVm),
                        FileServerView(serverVm: _serverVm),
                        VerifyView(verifyVm: _verifyVm),
                        SettingsView(appVm: _appVm),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
        );
      },
    );
  }
}
