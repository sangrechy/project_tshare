import 'dart:io';
import 'package:file_picker/file_picker.dart';
import 'package:flutter/material.dart';
import '../../core/constants/app_constants.dart';
import '../../core/theme/app_theme.dart';
import '../viewmodels/app_viewmodel.dart';

class SettingsView extends StatelessWidget {
  final AppViewModel appVm;

  const SettingsView({
    super.key,
    required this.appVm,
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
              // ============================================================
              // 1. HEADER CARD (DevWidgets 22dp Card)
              // ============================================================
              Container(
                decoration: AppTheme.cardDecoration(),
                padding: const EdgeInsets.all(18),
                child: Row(
                  children: [
                    Container(
                      width: 44,
                      height: 44,
                      decoration: BoxDecoration(
                        color: AppTheme.themeInnerBoxBg,
                        shape: BoxShape.circle,
                        border: Border.all(color: AppTheme.themeCardBorder),
                      ),
                      child: const Icon(
                        Icons.settings_rounded,
                        color: AppTheme.themeTextPrimary,
                        size: 24,
                      ),
                    ),
                    const SizedBox(width: 16),
                    const Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          'APPLICATION SETTINGS',
                          style: TextStyle(
                            fontSize: 16,
                            fontWeight: FontWeight.bold,
                            color: AppTheme.themeTextPrimary,
                            letterSpacing: 0.3,
                          ),
                        ),
                        SizedBox(height: 2),
                        Text(
                          'Manage storage directories, network protocol framing, and hashing security.',
                          style: TextStyle(fontSize: 12, color: AppTheme.themeTextSecondary),
                        ),
                      ],
                    ),
                  ],
                ),
              ),

              const SizedBox(height: 16),

              // ============================================================
              // 2. DOWNLOAD PATH SETTING CARD (Inner Div Box Architecture)
              // ============================================================
              Container(
                decoration: AppTheme.cardDecoration(),
                padding: const EdgeInsets.all(18),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const Row(
                      children: [
                        Icon(Icons.folder_rounded, color: AppTheme.themeTextPrimary, size: 18),
                        SizedBox(width: 8),
                        Text(
                          'DEFAULT DOWNLOAD DIRECTORY',
                          style: TextStyle(
                            fontSize: 11.5,
                            fontWeight: FontWeight.bold,
                            color: AppTheme.themeTextSecondary,
                            letterSpacing: 0.8,
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: 12),
                    Row(
                      children: [
                        Expanded(
                          child: Container(
                            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
                            decoration: AppTheme.innerBoxDecoration(radius: 12),
                            child: Text(
                              appVm.downloadDirectory,
                              style: const TextStyle(fontSize: 12.5, fontFamily: 'monospace', color: Colors.white),
                            ),
                          ),
                        ),
                        const SizedBox(width: 12),
                        ElevatedButton.icon(
                          onPressed: () async {
                            final selected = await FilePicker.getDirectoryPath();
                            if (selected != null) {
                              await appVm.setDownloadDirectory(selected);
                            }
                          },
                          icon: const Icon(Icons.folder_open_rounded, size: 16, color: Colors.black),
                          label: const Text('BROWSE'),
                          style: ElevatedButton.styleFrom(
                            backgroundColor: Colors.white,
                            foregroundColor: Colors.black,
                            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                            padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 14),
                            elevation: 0,
                          ),
                        ),
                      ],
                    ),
                  ],
                ),
              ),

              const SizedBox(height: 16),

              // ============================================================
              // 3. INTEGRITY HASH MODE SETTING CARD
              // ============================================================
              Container(
                decoration: AppTheme.cardDecoration(),
                padding: const EdgeInsets.all(18),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const Row(
                      children: [
                        Icon(Icons.security_rounded, color: AppTheme.themeTextPrimary, size: 18),
                        SizedBox(width: 8),
                        Text(
                          'BLOCK INTEGRITY MODE',
                          style: TextStyle(
                            fontSize: 11.5,
                            fontWeight: FontWeight.bold,
                            color: AppTheme.themeTextSecondary,
                            letterSpacing: 0.8,
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: 6),
                    const Text(
                      'Select the checksum calculation applied per 4 MB streaming frame:',
                      style: TextStyle(fontSize: 12, color: AppTheme.themeTextMuted),
                    ),
                    const SizedBox(height: 14),
                    _buildRadioOption(
                      title: 'CRC32 (Recommended)',
                      description: 'Ultra fast 32-bit hardware cyclic redundancy check. Lowest CPU usage with corruption detection.',
                      value: 'crc32',
                      groupValue: appVm.defaultHashMode,
                      onChanged: (val) => appVm.setHashMode(val!),
                    ),
                    const SizedBox(height: 10),
                    _buildRadioOption(
                      title: 'SHA-256 (High Security)',
                      description: 'Cryptographic hash checking per 4 MB chunk. Guards against malicious alteration and packet tampering.',
                      value: 'sha256',
                      groupValue: appVm.defaultHashMode,
                      onChanged: (val) => appVm.setHashMode(val!),
                    ),
                    const SizedBox(height: 10),
                    _buildRadioOption(
                      title: 'None (Raw Throughput)',
                      description: 'Zero checksum verification overhead for maximum transfer speed over reliable networks.',
                      value: 'none',
                      groupValue: appVm.defaultHashMode,
                      onChanged: (val) => appVm.setHashMode(val!),
                    ),
                  ],
                ),
              ),

              const SizedBox(height: 16),

              // ============================================================
              // 4. NETWORK DIAGNOSTICS & SYSTEM INFORMATION CARD
              // ============================================================
              Container(
                decoration: AppTheme.cardDecoration(),
                padding: const EdgeInsets.all(18),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const Row(
                      children: [
                        Icon(Icons.info_outline_rounded, color: AppTheme.themeTextPrimary, size: 18),
                        SizedBox(width: 8),
                        Text(
                          'SYSTEM & PROTOCOL INFORMATION',
                          style: TextStyle(
                            fontSize: 11.5,
                            fontWeight: FontWeight.bold,
                            color: AppTheme.themeTextSecondary,
                            letterSpacing: 0.8,
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: 14),
                    _buildInfoRow('Device Hostname', Platform.localHostname),
                    _buildInfoRow('Operating System', '${Platform.operatingSystem} ${Platform.operatingSystemVersion}'),
                    _buildInfoRow('TCP Streaming Port', '${AppConstants.tcpTransferPort}'),
                    _buildInfoRow('UDP Discovery Port', '${AppConstants.discoveryPort}'),
                    _buildInfoRow('HTTP Web Portal Port', '${AppConstants.portalPort}'),
                    _buildInfoRow('Streaming Block Size', '4 MB (4,194,304 bytes)'),
                    _buildInfoRow('Protocol Version', 'v4.0.0 (TSHR Magic: 0x54534852)'),
                  ],
                ),
              ),
            ],
          ),
        );
      },
    );
  }

  Widget _buildRadioOption({
    required String title,
    required String description,
    required String value,
    required String groupValue,
    required ValueChanged<String?> onChanged,
  }) {
    final isSelected = value == groupValue;

    return InkWell(
      onTap: () => onChanged(value),
      borderRadius: BorderRadius.circular(12),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
        decoration: BoxDecoration(
          color: isSelected ? AppTheme.themeCardBgElevated : AppTheme.themeInnerBoxBg,
          borderRadius: BorderRadius.circular(12),
          border: Border.all(
            color: isSelected ? Colors.white : AppTheme.themeInnerBoxBorder,
            width: isSelected ? 1.5 : 1,
          ),
        ),
        child: Row(
          children: [
            Container(
              width: 18,
              height: 18,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                border: Border.all(
                  color: isSelected ? Colors.white : AppTheme.themeTextMuted,
                  width: isSelected ? 2 : 1.5,
                ),
              ),
              child: isSelected
                  ? Center(
                      child: Container(
                        width: 8,
                        height: 8,
                        decoration: const BoxDecoration(
                          shape: BoxShape.circle,
                          color: Colors.white,
                        ),
                      ),
                    )
                  : null,
            ),
            const SizedBox(width: 12),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    title,
                    style: TextStyle(
                      fontSize: 13,
                      fontWeight: isSelected ? FontWeight.bold : FontWeight.w600,
                      color: isSelected ? Colors.white : const Color(0xFFD4D4D4),
                    ),
                  ),
                  const SizedBox(height: 2),
                  Text(
                    description,
                    style: const TextStyle(fontSize: 11, color: AppTheme.themeTextMuted),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildInfoRow(String label, String value) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Text(label, style: const TextStyle(fontSize: 12, color: AppTheme.themeTextSecondary)),
          Flexible(
            child: Text(
              value,
              style: const TextStyle(
                fontSize: 12,
                color: Colors.white,
                fontFamily: 'monospace',
                fontWeight: FontWeight.w600,
              ),
              textAlign: TextAlign.end,
              overflow: TextOverflow.ellipsis,
            ),
          ),
        ],
      ),
    );
  }
}
