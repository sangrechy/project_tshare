import 'package:flutter/material.dart';
import 'package:qr_flutter/qr_flutter.dart';
import '../../core/theme/app_theme.dart';
import '../viewmodels/server_viewmodel.dart';

class FileServerView extends StatelessWidget {
  final ServerViewModel serverVm;

  const FileServerView({
    super.key,
    required this.serverVm,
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
              // 1. TOP SERVER CONTROL CARD (DevWidgets 22dp Card)
              // ============================================================
              Container(
                decoration: AppTheme.cardDecoration(),
                padding: const EdgeInsets.all(18),
                child: isMobile
                    ? Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Row(
                            children: [
                              Container(
                                width: 42,
                                height: 42,
                                decoration: BoxDecoration(
                                  color: AppTheme.themeInnerBoxBg,
                                  shape: BoxShape.circle,
                                  border: Border.all(color: AppTheme.themeCardBorder),
                                ),
                                child: const Icon(
                                  Icons.public_rounded,
                                  color: AppTheme.themeTextPrimary,
                                  size: 22,
                                ),
                              ),
                              const SizedBox(width: 14),
                              Expanded(
                                child: Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    const Text(
                                      'EMBEDDED LAN FILE SERVER',
                                      style: TextStyle(
                                        fontSize: 15,
                                        fontWeight: FontWeight.bold,
                                        color: AppTheme.themeTextPrimary,
                                        letterSpacing: 0.3,
                                      ),
                                    ),
                                    const SizedBox(height: 3),
                                    _buildStatusPill(),
                                  ],
                                ),
                              ),
                            ],
                          ),
                          const SizedBox(height: 12),
                          Text(
                            serverVm.isRunning
                                ? 'Web portal accessible on LAN at ${serverVm.portalUrl}'
                                : 'Host files over HTTP for any phone, tablet, or PC browser without installing an app.',
                            style: const TextStyle(fontSize: 12, color: AppTheme.themeTextSecondary),
                          ),
                          const SizedBox(height: 14),
                          SizedBox(
                            width: double.infinity,
                            child: _buildToggleButton(),
                          ),
                        ],
                      )
                    : Row(
                        children: [
                          Container(
                            width: 46,
                            height: 46,
                            decoration: BoxDecoration(
                              color: AppTheme.themeInnerBoxBg,
                              shape: BoxShape.circle,
                              border: Border.all(color: AppTheme.themeCardBorder),
                            ),
                            child: const Icon(
                              Icons.public_rounded,
                              color: AppTheme.themeTextPrimary,
                              size: 24,
                            ),
                          ),
                          const SizedBox(width: 16),
                          Expanded(
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Row(
                                  children: [
                                    const Text(
                                      'EMBEDDED LAN FILE SERVER',
                                      style: TextStyle(
                                        fontSize: 16,
                                        fontWeight: FontWeight.bold,
                                        color: AppTheme.themeTextPrimary,
                                        letterSpacing: 0.3,
                                      ),
                                    ),
                                    const SizedBox(width: 12),
                                    _buildStatusPill(),
                                  ],
                                ),
                                const SizedBox(height: 4),
                                Text(
                                  serverVm.isRunning
                                      ? 'Web portal accessible on LAN at ${serverVm.portalUrl}'
                                      : 'Host files over HTTP for any phone, tablet, or PC browser without installing an app.',
                                  style: const TextStyle(fontSize: 12.5, color: AppTheme.themeTextSecondary),
                                ),
                              ],
                            ),
                          ),
                          const SizedBox(width: 16),
                          _buildToggleButton(),
                        ],
                      ),
              ),

              const SizedBox(height: 16),

              // ============================================================
              // 2. PORTAL URL & QR CODE + SHARED FOLDER CONFIGURATION
              // ============================================================
              if (isMobile) ...[
                _buildQrCodeCard(context),
                const SizedBox(height: 16),
                _buildSharedFolderCard(context),
                const SizedBox(height: 16),
                _buildSharedFilesListCard(context),
              ] else ...[
                Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    // Mobile QR Code Box
                    Expanded(flex: 4, child: _buildQrCodeCard(context)),
                    const SizedBox(width: 16),
                    // Shared Directory & Files
                    Expanded(
                      flex: 6,
                      child: Column(
                        children: [
                          _buildSharedFolderCard(context),
                          const SizedBox(height: 16),
                          _buildSharedFilesListCard(context),
                        ],
                      ),
                    ),
                  ],
                ),
              ],
            ],
          ),
        );
      },
    );
  }

  Widget _buildStatusPill() {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
      decoration: BoxDecoration(
        color: AppTheme.themePillBg,
        borderRadius: BorderRadius.circular(8),
        border: Border.all(
          color: serverVm.isRunning
              ? AppTheme.themeAccentGreen.withAlpha(80)
              : AppTheme.themePillBorder,
        ),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Container(
            width: 7,
            height: 7,
            decoration: BoxDecoration(
              shape: BoxShape.circle,
              color: serverVm.isRunning ? AppTheme.themeAccentGreen : AppTheme.themeTextMuted,
            ),
          ),
          const SizedBox(width: 6),
          Text(
            serverVm.isRunning ? 'RUNNING' : 'STOPPED',
            style: TextStyle(
              fontSize: 10,
              fontWeight: FontWeight.bold,
              color: serverVm.isRunning ? AppTheme.themeAccentGreen : AppTheme.themeTextMuted,
              letterSpacing: 0.8,
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildToggleButton() {
    return ElevatedButton.icon(
      onPressed: () => serverVm.toggleServer(),
      icon: Icon(
        serverVm.isRunning ? Icons.stop_rounded : Icons.play_arrow_rounded,
        size: 16,
        color: serverVm.isRunning ? Colors.white : Colors.black,
      ),
      label: Text(serverVm.isRunning ? 'STOP SERVER' : 'START SERVER'),
      style: ElevatedButton.styleFrom(
        backgroundColor: serverVm.isRunning ? AppTheme.themeCardBgElevated : Colors.white,
        foregroundColor: serverVm.isRunning ? Colors.white : Colors.black,
        side: serverVm.isRunning ? const BorderSide(color: AppTheme.themeCardBorder) : BorderSide.none,
        padding: const EdgeInsets.symmetric(horizontal: 22, vertical: 14),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
        elevation: 0,
      ),
    );
  }

  Widget _buildQrCodeCard(BuildContext context) {
    return Container(
      decoration: AppTheme.cardDecoration(),
      padding: const EdgeInsets.all(18),
      child: Column(
        children: [
          const Row(
            children: [
              Icon(Icons.qr_code_scanner_rounded, size: 18, color: AppTheme.themeTextPrimary),
              SizedBox(width: 8),
              Text(
                'MOBILE QR CODE',
                style: TextStyle(
                  fontSize: 12,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.themeTextSecondary,
                  letterSpacing: 0.8,
                ),
              ),
            ],
          ),
          const SizedBox(height: 16),
          Container(
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              color: Colors.white,
              borderRadius: BorderRadius.circular(14),
            ),
            child: QrImageView(
              data: serverVm.portalUrl,
              version: QrVersions.auto,
              size: 160.0,
            ),
          ),
          const SizedBox(height: 14),
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
            decoration: AppTheme.innerBoxDecoration(radius: 10),
            child: Text(
              serverVm.portalUrl,
              style: const TextStyle(
                fontSize: 13,
                fontWeight: FontWeight.bold,
                color: AppTheme.themeTextPrimary,
                fontFamily: 'monospace',
              ),
            ),
          ),
          const SizedBox(height: 6),
          const Text(
            'Scan with mobile phone camera to download or upload files',
            style: TextStyle(fontSize: 11, color: AppTheme.themeTextMuted),
            textAlign: TextAlign.center,
          ),
        ],
      ),
    );
  }

  Widget _buildSharedFolderCard(BuildContext context) {
    return Container(
      decoration: AppTheme.cardDecoration(),
      padding: const EdgeInsets.all(18),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              const Icon(Icons.folder_shared_rounded, size: 18, color: AppTheme.themeTextPrimary),
              const SizedBox(width: 8),
              const Text(
                'SHARED FOLDER',
                style: TextStyle(
                  fontSize: 12,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.themeTextSecondary,
                  letterSpacing: 0.8,
                ),
              ),
              const Spacer(),
              OutlinedButton.icon(
                onPressed: () => serverVm.pickSharedFolder(),
                icon: const Icon(Icons.folder_open_rounded, size: 14),
                label: const Text('CHANGE FOLDER', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
                style: OutlinedButton.styleFrom(
                  foregroundColor: AppTheme.themeTextPrimary,
                  side: const BorderSide(color: AppTheme.themeCardBorder),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10)),
                  padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                ),
              ),
            ],
          ),
          const SizedBox(height: 10),
          Container(
            width: double.infinity,
            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
            decoration: AppTheme.innerBoxDecoration(radius: 10),
            child: Text(
              serverVm.sharedFolder,
              style: const TextStyle(fontFamily: 'monospace', fontSize: 12, color: AppTheme.themeTextPrimary),
            ),
          ),
          const SizedBox(height: 12),
          Material(
            type: MaterialType.transparency,
            child: SwitchListTile(
              contentPadding: EdgeInsets.zero,
              activeThumbColor: Colors.white,
              activeTrackColor: const Color(0xFF444444),
              title: const Text('Allow Mobile Uploads', style: TextStyle(fontSize: 13, fontWeight: FontWeight.bold, color: AppTheme.themeTextPrimary)),
              subtitle: const Text('Permit connected devices to upload files into your folder', style: TextStyle(fontSize: 11, color: AppTheme.themeTextSecondary)),
              value: serverVm.allowUploads,
              onChanged: (val) => serverVm.setAllowUploads(val),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildSharedFilesListCard(BuildContext context) {
    return Container(
      decoration: AppTheme.cardDecoration(),
      padding: const EdgeInsets.all(18),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              const Icon(Icons.list_alt_rounded, size: 18, color: AppTheme.themeTextPrimary),
              const SizedBox(width: 8),
              Text(
                'FILES IN HOSTED FOLDER (${serverVm.sharedFiles.length})',
                style: const TextStyle(
                  fontSize: 12,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.themeTextSecondary,
                  letterSpacing: 0.8,
                ),
              ),
              const Spacer(),
              IconButton(
                icon: const Icon(Icons.refresh_rounded, size: 18, color: AppTheme.themeTextPrimary),
                onPressed: () => serverVm.refreshFiles(),
                tooltip: 'Refresh File List',
              ),
            ],
          ),
          const SizedBox(height: 10),
          if (serverVm.sharedFiles.isEmpty)
            Container(
              height: 120,
              alignment: Alignment.center,
              child: const Text('No files currently in shared folder.', style: TextStyle(color: AppTheme.themeTextMuted, fontSize: 12)),
            )
          else
            Container(
              height: 140,
              decoration: AppTheme.innerBoxDecoration(radius: 12),
              child: ListView.separated(
                padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                itemCount: serverVm.sharedFiles.length,
                separatorBuilder: (_, _) => const Divider(color: AppTheme.themeInnerBoxBorder, height: 1),
                itemBuilder: (context, idx) {
                  final file = serverVm.sharedFiles[idx];
                  return ListTile(
                    dense: true,
                    leading: const Icon(Icons.insert_drive_file_rounded, color: AppTheme.themeTextPrimary, size: 16),
                    title: Text(file.name, style: const TextStyle(fontSize: 12.5, fontWeight: FontWeight.w600, color: AppTheme.themeTextPrimary)),
                    trailing: Text(file.formattedSize, style: const TextStyle(fontSize: 11, color: AppTheme.themeTextSecondary)),
                  );
                },
              ),
            ),
        ],
      ),
    );
  }
}
