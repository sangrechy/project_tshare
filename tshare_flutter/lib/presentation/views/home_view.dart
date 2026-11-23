import 'package:file_picker/file_picker.dart';
import 'package:flutter/material.dart';
import '../../core/theme/app_theme.dart';
import '../viewmodels/app_viewmodel.dart';
import '../viewmodels/sharing_viewmodel.dart';
import '../widgets/circular_telemetry_gauge.dart';
import '../widgets/custom_progress_bar.dart';
import '../widgets/terminal_log_view.dart';

class HomeView extends StatelessWidget {
  final AppViewModel appVm;
  final SharingViewModel sharingVm;

  const HomeView({
    super.key,
    required this.appVm,
    required this.sharingVm,
  });

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final isMobile = constraints.maxWidth < 768;

        return SingleChildScrollView(
          padding: EdgeInsets.symmetric(
            horizontal: isMobile ? 12 : 20,
            vertical: isMobile ? 12 : 16,
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              // -------------------------------------------------------------
              // 1. HOST PROFILE & STATUS CARD (DevWidgets User Profile Card)
              // -------------------------------------------------------------
              _buildHostProfileCard(context, isMobile),
              const SizedBox(height: 16),

              // -------------------------------------------------------------
              // 2. REAL-TIME TELEMETRY & METRIC GAUGE CARD (DevWidgets Gauge Card)
              // -------------------------------------------------------------
              _buildTelemetryGaugeCard(context, isMobile),
              const SizedBox(height: 16),

              // -------------------------------------------------------------
              // 3. FEATURE QUICK LAUNCHERS (DevWidgets Section Grid)
              // -------------------------------------------------------------
              _buildQuickLaunchers(context, isMobile),
              const SizedBox(height: 16),

              // -------------------------------------------------------------
              // 4. LIVE PROTOCOL & SUBMISSION FEED (DevWidgets Recent Feed)
              // -------------------------------------------------------------
              _buildProtocolFeedCard(context, isMobile),
              const SizedBox(height: 16),

              // -------------------------------------------------------------
              // 5. STORAGE DIRECTORY CARD (DevWidgets Settings Card Box)
              // -------------------------------------------------------------
              _buildStorageCard(context, isMobile),
            ],
          ),
        );
      },
    );
  }

  // 1. Host Profile & Status Card
  Widget _buildHostProfileCard(BuildContext context, bool isMobile) {
    return Container(
      decoration: AppTheme.cardDecoration(),
      padding: const EdgeInsets.all(16),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          // Div Box 1: User / Node Handle Container
          Flexible(
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
              decoration: AppTheme.innerBoxDecoration(),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Container(
                    width: 24,
                    height: 24,
                    decoration: BoxDecoration(
                      color: AppTheme.themeCardBgElevated,
                      shape: BoxShape.circle,
                      border: Border.all(color: AppTheme.themeCardBorder),
                    ),
                    child: const Icon(
                      Icons.cell_tower_rounded,
                      size: 14,
                      color: AppTheme.themeTextPrimary,
                    ),
                  ),
                  const SizedBox(width: 10),
                  Flexible(
                    child: Text(
                      sharingVm.isTransferring
                          ? '@transfer_session:${sharingVm.peerName}'
                          : '@tshare_node:50001',
                      style: const TextStyle(
                        color: AppTheme.themeTextPrimary,
                        fontSize: 15,
                        fontWeight: FontWeight.bold,
                        letterSpacing: 0.3,
                      ),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                ],
              ),
            ),
          ),

          const SizedBox(width: 12),

          // Status Badge Pill
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
            decoration: BoxDecoration(
              color: AppTheme.themeInnerBoxBg,
              borderRadius: BorderRadius.circular(14),
              border: Border.all(
                color: sharingVm.isTransferring
                    ? AppTheme.themeAccentGreen.withAlpha(80)
                    : AppTheme.themeInnerBoxBorder,
              ),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Container(
                  width: 8,
                  height: 8,
                  decoration: BoxDecoration(
                    shape: BoxShape.circle,
                    color: sharingVm.isTransferring
                        ? AppTheme.themeAccentGreen
                        : AppTheme.themeAccentAmber,
                  ),
                ),
                const SizedBox(width: 8),
                Text(
                  sharingVm.isTransferring ? 'STREAMING' : 'READY',
                  style: TextStyle(
                    fontSize: 12,
                    fontWeight: FontWeight.bold,
                    letterSpacing: 0.5,
                    color: sharingVm.isTransferring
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
  }

  // 2. Telemetry Gauge & Metric Pills Card (matches LeetCode Solved Gauge Card)
  Widget _buildTelemetryGaugeCard(BuildContext context, bool isMobile) {
    return Container(
      decoration: AppTheme.cardDecoration(),
      padding: const EdgeInsets.all(18),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              const Text(
                'REAL-TIME TELEMETRY',
                style: TextStyle(
                  color: AppTheme.themeTextPrimary,
                  fontSize: 15,
                  fontWeight: FontWeight.bold,
                  letterSpacing: 0.3,
                ),
              ),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                decoration: BoxDecoration(
                  color: AppTheme.themePillBg,
                  borderRadius: BorderRadius.circular(6),
                  border: Border.all(color: AppTheme.themePillBorder),
                ),
                child: Text(
                  sharingVm.activeHashMode.toUpperCase(),
                  style: const TextStyle(
                    fontSize: 10,
                    fontWeight: FontWeight.w800,
                    color: AppTheme.themeTextSecondary,
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 16),
          if (isMobile) ...[
            Center(
              child: CircularTelemetryGauge(
                value: sharingVm.currentSpeedMbps,
                maxValue: 200,
                label: 'Speed',
                unit: 'MB/s',
                primaryColor: AppTheme.themeTextPrimary,
              ),
            ),
            const SizedBox(height: 16),
            _buildMetricPill(
              label: 'Throughput',
              valueText: '${sharingVm.currentSpeedMbps.toStringAsFixed(1)} MB/s',
              fraction: (sharingVm.currentSpeedMbps / 200.0).clamp(0.0, 1.0),
              color: AppTheme.themeTextPrimary,
            ),
            const SizedBox(height: 8),
            _buildMetricPill(
              label: 'Engine CPU',
              valueText: '${sharingVm.currentCpuPercent.toStringAsFixed(0)} %',
              fraction: (sharingVm.currentCpuPercent / 100.0).clamp(0.0, 1.0),
              color: AppTheme.themeAccentSilver,
            ),
            const SizedBox(height: 8),
            _buildMetricPill(
              label: 'Transferred',
              valueText: '${(sharingVm.transferredBytes / (1024 * 1024)).toStringAsFixed(1)} MB',
              fraction: sharingVm.currentProgress,
              color: AppTheme.themeAccentMedium,
            ),
          ] else ...[
            Row(
              crossAxisAlignment: CrossAxisAlignment.center,
              children: [
                CircularTelemetryGauge(
                  value: sharingVm.currentSpeedMbps,
                  maxValue: 200,
                  label: 'Speed',
                  unit: 'MB/s',
                  primaryColor: AppTheme.themeTextPrimary,
                ),
                const SizedBox(width: 24),
                Expanded(
                  child: Column(
                    children: [
                      _buildMetricPill(
                        label: 'Throughput (Max 200 MB/s)',
                        valueText: '${sharingVm.currentSpeedMbps.toStringAsFixed(1)} MB/s',
                        fraction: (sharingVm.currentSpeedMbps / 200.0).clamp(0.0, 1.0),
                        color: AppTheme.themeTextPrimary,
                      ),
                      const SizedBox(height: 10),
                      _buildMetricPill(
                        label: 'Engine CPU Workload',
                        valueText: '${sharingVm.currentCpuPercent.toStringAsFixed(0)} %',
                        fraction: (sharingVm.currentCpuPercent / 100.0).clamp(0.0, 1.0),
                        color: AppTheme.themeAccentSilver,
                      ),
                      const SizedBox(height: 10),
                      _buildMetricPill(
                        label: 'Session Block Progress',
                        valueText: '${(sharingVm.transferredBytes / (1024 * 1024)).toStringAsFixed(1)} / ${(sharingVm.totalBytes / (1024 * 1024)).toStringAsFixed(1)} MB',
                        fraction: sharingVm.currentProgress,
                        color: AppTheme.themeAccentMedium,
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ],
          const SizedBox(height: 16),
          CustomProgressBar(
            progress: sharingVm.currentProgress,
            leftLabel: sharingVm.isTransferring
                ? 'File ${sharingVm.currentFileIndex} of ${sharingVm.totalFiles}: ${sharingVm.currentFileName}'
                : 'Session Idle • Engine Ready',
            rightLabel: sharingVm.isTransferring
                ? 'ETA: ${sharingVm.etaSeconds}s'
                : '0 MB',
            primaryColor: AppTheme.themeTextPrimary,
          ),
        ],
      ),
    );
  }

  // Helper matching DifficultyPill from project_dev_android_widgets
  Widget _buildMetricPill({
    required String label,
    required String valueText,
    required double fraction,
    required Color color,
  }) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
      decoration: AppTheme.innerBoxDecoration(radius: 12),
      child: Column(
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Row(
                children: [
                  Container(
                    width: 7,
                    height: 7,
                    decoration: BoxDecoration(shape: BoxShape.circle, color: color),
                  ),
                  const SizedBox(width: 8),
                  Text(
                    label,
                    style: TextStyle(color: color, fontSize: 12, fontWeight: FontWeight.bold),
                  ),
                ],
              ),
              Text(
                valueText,
                style: const TextStyle(
                  color: Colors.white,
                  fontSize: 12,
                  fontWeight: FontWeight.bold,
                  fontFamily: 'monospace',
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          // 5dp Sleek Progress Bar
          ClipRRect(
            borderRadius: BorderRadius.circular(3),
            child: Container(
              height: 5,
              width: double.infinity,
              color: const Color(0x26FFFFFF),
              alignment: Alignment.centerLeft,
              child: FractionallySizedBox(
                widthFactor: fraction.clamp(0.0, 1.0),
                child: Container(color: color),
              ),
            ),
          ),
        ],
      ),
    );
  }

  // 3. Feature Quick Launchers
  Widget _buildQuickLaunchers(BuildContext context, bool isMobile) {
    final cards = [
      _buildLauncherItem(
        title: 'P2P FILE SHARING',
        subtitle: 'Rotary dial & P2P transmission over WiFi, Ethernet & BLE',
        icon: Icons.swap_horizontal_circle_outlined,
        badgeText: 'P2P DIRECT',
        onTap: () => appVm.setNavIndex(1),
      ),
      _buildLauncherItem(
        title: 'LAN HTTP SERVER',
        subtitle: 'Embedded HTTP portal for phones, tablets & desktop browsers',
        icon: Icons.public_rounded,
        badgeText: 'HTTP PORTAL',
        onTap: () => appVm.setNavIndex(2),
      ),
      _buildLauncherItem(
        title: 'INTEGRITY AUDIT',
        subtitle: 'Cryptographic SHA-256 bit-for-bit authenticity comparison',
        icon: Icons.verified_user_rounded,
        badgeText: 'AUDIT',
        onTap: () => appVm.setNavIndex(3),
      ),
    ];

    if (isMobile) {
      return Column(
        children: cards.map((c) => Padding(padding: const EdgeInsets.only(bottom: 12), child: c)).toList(),
      );
    }

    return Row(
      children: cards
          .map((c) => Expanded(
                child: Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 6),
                  child: c,
                ),
              ))
          .toList(),
    );
  }

  Widget _buildLauncherItem({
    required String title,
    required String subtitle,
    required IconData icon,
    required String badgeText,
    required VoidCallback onTap,
  }) {
    return Container(
      decoration: AppTheme.cardDecoration(),
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Container(
                width: 38,
                height: 38,
                decoration: BoxDecoration(
                  color: AppTheme.themeInnerBoxBg,
                  shape: BoxShape.circle,
                  border: Border.all(color: AppTheme.themeCardBorder),
                ),
                child: Icon(icon, color: AppTheme.themeTextPrimary, size: 20),
              ),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                decoration: BoxDecoration(
                  color: AppTheme.themePillBg,
                  borderRadius: BorderRadius.circular(6),
                  border: Border.all(color: AppTheme.themePillBorder),
                ),
                child: Text(
                  badgeText,
                  style: const TextStyle(fontSize: 9.5, fontWeight: FontWeight.w800, color: AppTheme.themeTextSecondary),
                ),
              ),
            ],
          ),
          const SizedBox(height: 14),
          Text(
            title,
            style: const TextStyle(
              fontSize: 14,
              fontWeight: FontWeight.bold,
              color: AppTheme.themeTextPrimary,
              letterSpacing: 0.5,
            ),
          ),
          const SizedBox(height: 4),
          Text(
            subtitle,
            style: const TextStyle(
              fontSize: 11.5,
              color: AppTheme.themeTextSecondary,
              height: 1.35,
            ),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
          ),
          const SizedBox(height: 14),
          SizedBox(
            width: double.infinity,
            child: ElevatedButton(
              onPressed: onTap,
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.themeCardBgElevated,
                foregroundColor: AppTheme.themeTextPrimary,
                side: const BorderSide(color: AppTheme.themeCardBorder),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                padding: const EdgeInsets.symmetric(vertical: 10),
              ),
              child: const Row(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  Text(
                    'LAUNCH MODULE',
                    style: TextStyle(fontSize: 11.5, fontWeight: FontWeight.bold, letterSpacing: 0.5),
                  ),
                  SizedBox(width: 6),
                  Icon(Icons.arrow_forward_rounded, size: 14),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  // 4. Live Protocol & Terminal Feed
  Widget _buildProtocolFeedCard(BuildContext context, bool isMobile) {
    return Container(
      decoration: AppTheme.cardDecoration(),
      padding: const EdgeInsets.all(18),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              const Row(
                children: [
                  Icon(Icons.terminal_rounded, size: 18, color: AppTheme.themeTextPrimary),
                  SizedBox(width: 8),
                  Text(
                    'LIVE PROTOCOL FEED',
                    style: TextStyle(
                      color: AppTheme.themeTextPrimary,
                      fontSize: 14,
                      fontWeight: FontWeight.bold,
                      letterSpacing: 0.3,
                    ),
                  ),
                ],
              ),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                decoration: BoxDecoration(
                  color: AppTheme.themePillBg,
                  borderRadius: BorderRadius.circular(6),
                  border: Border.all(color: AppTheme.themePillBorder),
                ),
                child: Text(
                  '${sharingVm.logs.length} EVENTS',
                  style: const TextStyle(
                    fontSize: 10,
                    fontWeight: FontWeight.w800,
                    color: AppTheme.themeTextSecondary,
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 12),
          TerminalLogView(
            logs: sharingVm.logs,
            height: isMobile ? 200 : 240,
          ),
        ],
      ),
    );
  }

  // 5. Storage Directory Card
  Widget _buildStorageCard(BuildContext context, bool isMobile) {
    return Container(
      decoration: AppTheme.cardDecoration(),
      padding: const EdgeInsets.all(18),
      child: isMobile
          ? Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                const Row(
                  children: [
                    Icon(Icons.folder_open_rounded, color: AppTheme.themeTextPrimary, size: 20),
                    SizedBox(width: 10),
                    Text(
                      'DEFAULT DOWNLOAD DIRECTORY',
                      style: TextStyle(fontSize: 11, fontWeight: FontWeight.w800, color: AppTheme.themeTextSecondary),
                    ),
                  ],
                ),
                const SizedBox(height: 8),
                Container(
                  width: double.infinity,
                  padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
                  decoration: AppTheme.innerBoxDecoration(),
                  child: Text(
                    appVm.downloadDirectory,
                    style: const TextStyle(fontSize: 12, color: AppTheme.themeTextPrimary, fontFamily: 'monospace'),
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
                const SizedBox(height: 10),
                SizedBox(
                  width: double.infinity,
                  child: OutlinedButton.icon(
                    onPressed: () async {
                      final selected = await FilePicker.getDirectoryPath();
                      if (selected != null) {
                        await appVm.setDownloadDirectory(selected);
                      }
                    },
                    icon: const Icon(Icons.edit_location_alt_outlined, size: 16),
                    label: const Text('CHANGE FOLDER'),
                    style: OutlinedButton.styleFrom(
                      foregroundColor: AppTheme.themeTextPrimary,
                      side: const BorderSide(color: AppTheme.themeCardBorder),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                    ),
                  ),
                ),
              ],
            )
          : Row(
              children: [
                Container(
                  width: 38,
                  height: 38,
                  decoration: BoxDecoration(
                    color: AppTheme.themeInnerBoxBg,
                    shape: BoxShape.circle,
                    border: Border.all(color: AppTheme.themeCardBorder),
                  ),
                  child: const Icon(Icons.folder_open_rounded, color: AppTheme.themeTextPrimary, size: 20),
                ),
                const SizedBox(width: 14),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      const Text(
                        'DEFAULT DOWNLOAD DIRECTORY',
                        style: TextStyle(fontSize: 11, fontWeight: FontWeight.w800, color: AppTheme.themeTextSecondary),
                      ),
                      const SizedBox(height: 4),
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                        decoration: AppTheme.innerBoxDecoration(radius: 8),
                        child: Text(
                          appVm.downloadDirectory,
                          style: const TextStyle(fontSize: 12, color: AppTheme.themeTextPrimary, fontFamily: 'monospace'),
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                    ],
                  ),
                ),
                const SizedBox(width: 14),
                OutlinedButton.icon(
                  onPressed: () async {
                    final selected = await FilePicker.getDirectoryPath();
                    if (selected != null) {
                      await appVm.setDownloadDirectory(selected);
                    }
                  },
                  icon: const Icon(Icons.edit_location_alt_outlined, size: 16),
                  label: const Text('CHANGE FOLDER'),
                  style: OutlinedButton.styleFrom(
                    foregroundColor: AppTheme.themeTextPrimary,
                    side: const BorderSide(color: AppTheme.themeCardBorder),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                    padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
                  ),
                ),
              ],
            ),
    );
  }
}
