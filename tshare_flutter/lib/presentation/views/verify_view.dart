import 'package:flutter/material.dart';
import '../../core/theme/app_theme.dart';
import '../../data/models/audit_result.dart';
import '../viewmodels/verify_viewmodel.dart';

class VerifyView extends StatelessWidget {
  final VerifyViewModel verifyVm;

  const VerifyView({
    super.key,
    required this.verifyVm,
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
                        Icons.verified_user_rounded,
                        color: AppTheme.themeTextPrimary,
                        size: 24,
                      ),
                    ),
                    const SizedBox(width: 16),
                    const Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            'PAIRWISE SHA-256 AUDIT & VERIFICATION',
                            style: TextStyle(
                              fontSize: 15,
                              fontWeight: FontWeight.bold,
                              color: AppTheme.themeTextPrimary,
                              letterSpacing: 0.3,
                            ),
                          ),
                          SizedBox(height: 3),
                          Text(
                            'Compare two files chunk-by-chunk using cryptographic SHA-256 digests to verify 100% bit-for-bit authenticity.',
                            style: TextStyle(fontSize: 12, color: AppTheme.themeTextSecondary),
                          ),
                        ],
                      ),
                    ),
                    if (verifyVm.originalPath != null || verifyVm.receivedPath != null) ...[
                      const SizedBox(width: 12),
                      OutlinedButton.icon(
                        onPressed: () => verifyVm.reset(),
                        icon: const Icon(Icons.refresh_rounded, size: 15),
                        label: const Text('RESET', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
                        style: OutlinedButton.styleFrom(
                          foregroundColor: AppTheme.themeTextPrimary,
                          side: const BorderSide(color: AppTheme.themeCardBorder),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10)),
                          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                        ),
                      ),
                    ],
                  ],
                ),
              ),

              const SizedBox(height: 16),

              // ============================================================
              // 2. SIDE-BY-SIDE SELECTORS (Original & Received)
              // ============================================================
              if (isMobile) ...[
                _buildFilePickerCard(
                  title: '1. ORIGINAL FILE',
                  filename: verifyVm.originalName,
                  path: verifyVm.originalPath,
                  sizeBytes: verifyVm.originalSize,
                  icon: Icons.file_present_rounded,
                  buttonLabel: 'SELECT ORIGINAL',
                  onSelect: () => verifyVm.pickOriginalFile(),
                ),
                const SizedBox(height: 14),
                _buildFilePickerCard(
                  title: '2. RECEIVED / TARGET FILE',
                  filename: verifyVm.receivedName,
                  path: verifyVm.receivedPath,
                  sizeBytes: verifyVm.receivedSize,
                  icon: Icons.download_done_rounded,
                  buttonLabel: 'SELECT RECEIVED',
                  onSelect: () => verifyVm.pickReceivedFile(),
                ),
              ] else ...[
                Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Expanded(
                      child: _buildFilePickerCard(
                        title: '1. ORIGINAL FILE',
                        filename: verifyVm.originalName,
                        path: verifyVm.originalPath,
                        sizeBytes: verifyVm.originalSize,
                        icon: Icons.file_present_rounded,
                        buttonLabel: 'SELECT ORIGINAL',
                        onSelect: () => verifyVm.pickOriginalFile(),
                      ),
                    ),
                    const SizedBox(width: 16),
                    Expanded(
                      child: _buildFilePickerCard(
                        title: '2. RECEIVED / TARGET FILE',
                        filename: verifyVm.receivedName,
                        path: verifyVm.receivedPath,
                        sizeBytes: verifyVm.receivedSize,
                        icon: Icons.download_done_rounded,
                        buttonLabel: 'SELECT RECEIVED',
                        onSelect: () => verifyVm.pickReceivedFile(),
                      ),
                    ),
                  ],
                ),
              ],

              const SizedBox(height: 20),

              // ============================================================
              // 3. VERIFY ACTION BUTTON
              // ============================================================
              Center(
                child: SizedBox(
                  width: 300,
                  height: 48,
                  child: ElevatedButton.icon(
                    onPressed: (verifyVm.originalPath == null || verifyVm.receivedPath == null || verifyVm.isVerifying)
                        ? null
                        : () => verifyVm.runVerification(),
                    icon: verifyVm.isVerifying
                        ? const SizedBox(width: 16, height: 16, child: CircularProgressIndicator(strokeWidth: 2, color: Colors.black))
                        : const Icon(Icons.fingerprint_rounded, size: 18, color: Colors.black),
                    label: Text(
                      verifyVm.isVerifying ? 'CALCULATING HASHES...' : 'VERIFY INTEGRITY',
                      style: const TextStyle(fontWeight: FontWeight.bold, letterSpacing: 0.8),
                    ),
                    style: ElevatedButton.styleFrom(
                      backgroundColor: Colors.white,
                      foregroundColor: Colors.black,
                      disabledBackgroundColor: const Color(0xFF222222),
                      disabledForegroundColor: const Color(0xFF666666),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                      elevation: 0,
                    ),
                  ),
                ),
              ),

              const SizedBox(height: 20),

              // ============================================================
              // 4. AUDIT RESULTS BANNER (Cryptographic SHA-256 Card)
              // ============================================================
              if (verifyVm.result != null)
                _buildResultBanner(verifyVm.result!),
            ],
          ),
        );
      },
    );
  }

  Widget _buildFilePickerCard({
    required String title,
    required String? filename,
    required String? path,
    required int sizeBytes,
    required IconData icon,
    required String buttonLabel,
    required VoidCallback onSelect,
  }) {
    final hasFile = filename != null && path != null;

    return Container(
      decoration: AppTheme.cardDecoration(),
      padding: const EdgeInsets.all(18),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(icon, color: AppTheme.themeTextPrimary, size: 18),
              const SizedBox(width: 8),
              Text(
                title,
                style: const TextStyle(
                  fontSize: 11.5,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.themeTextSecondary,
                  letterSpacing: 0.8,
                ),
              ),
              const Spacer(),
              if (hasFile)
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                  decoration: BoxDecoration(
                    color: AppTheme.themePillBg,
                    borderRadius: BorderRadius.circular(6),
                    border: Border.all(color: AppTheme.themePillBorder),
                  ),
                  child: const Text('LOADED', style: TextStyle(fontSize: 9.5, fontWeight: FontWeight.bold, color: AppTheme.themeAccentGreen)),
                ),
            ],
          ),
          const SizedBox(height: 14),
          if (hasFile) ...[
            Container(
              width: double.infinity,
              padding: const EdgeInsets.all(12),
              decoration: AppTheme.innerBoxDecoration(radius: 12),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    filename,
                    style: const TextStyle(fontSize: 13.5, fontWeight: FontWeight.bold, color: Colors.white),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                  const SizedBox(height: 4),
                  Text(
                    '${(sizeBytes / (1024 * 1024)).toStringAsFixed(2)} MB • $path',
                    style: const TextStyle(fontSize: 11, color: AppTheme.themeTextSecondary, fontFamily: 'monospace'),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ],
              ),
            ),
            const SizedBox(height: 12),
            OutlinedButton.icon(
              onPressed: onSelect,
              icon: const Icon(Icons.sync_rounded, size: 14),
              label: const Text('CHANGE FILE', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
              style: OutlinedButton.styleFrom(
                foregroundColor: Colors.white,
                side: const BorderSide(color: AppTheme.themeCardBorder),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10)),
                padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
              ),
            ),
          ] else ...[
            Container(
              height: 70,
              alignment: Alignment.center,
              child: const Text('No file selected', style: TextStyle(color: AppTheme.themeTextMuted, fontSize: 12)),
            ),
            SizedBox(
              width: double.infinity,
              child: ElevatedButton.icon(
                onPressed: onSelect,
                icon: const Icon(Icons.file_upload_outlined, size: 16),
                label: Text(buttonLabel),
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppTheme.themeCardBgElevated,
                  foregroundColor: Colors.white,
                  side: const BorderSide(color: AppTheme.themeCardBorder),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10)),
                  padding: const EdgeInsets.symmetric(vertical: 12),
                ),
              ),
            ),
          ],
        ],
      ),
    );
  }

  Widget _buildResultBanner(AuditResult result) {
    final isMatch = result.match;

    return Container(
      decoration: AppTheme.cardDecoration(),
      padding: const EdgeInsets.all(20),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(
                isMatch ? Icons.verified_rounded : Icons.warning_amber_rounded,
                color: isMatch ? AppTheme.themeAccentGreen : AppTheme.themeAccentRed,
                size: 26,
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Text(
                  isMatch ? 'VERIFICATION VERDICT: MATCH' : 'VERIFICATION VERDICT: MISMATCH',
                  style: TextStyle(
                    fontSize: 15,
                    fontWeight: FontWeight.w900,
                    color: isMatch ? AppTheme.themeAccentGreen : AppTheme.themeAccentRed,
                    letterSpacing: 0.5,
                  ),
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
                  '${result.durationSec}s',
                  style: const TextStyle(fontSize: 11, color: AppTheme.themeTextSecondary, fontFamily: 'monospace'),
                ),
              ),
            ],
          ),
          const SizedBox(height: 16),
          const Divider(color: AppTheme.themeCardBorder, height: 1),
          const SizedBox(height: 14),

          // Code block with cryptographic digests
          Container(
            padding: const EdgeInsets.all(14),
            decoration: BoxDecoration(
              color: AppTheme.themeCodeBlockBg,
              borderRadius: BorderRadius.circular(12),
              border: Border.all(color: AppTheme.themeInnerBoxBorder),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                _buildHashRow('Original SHA-256', result.originalHash, isMatch ? Colors.white : AppTheme.themeTextSecondary),
                const SizedBox(height: 12),
                _buildHashRow('Received SHA-256', result.receivedHash, isMatch ? Colors.white : const Color(0xFFE5E5E5)),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildHashRow(String label, String hash, Color textColor) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          label.toUpperCase(),
          style: const TextStyle(
            fontSize: 10,
            fontWeight: FontWeight.w800,
            color: AppTheme.themeTextMuted,
            letterSpacing: 0.8,
          ),
        ),
        const SizedBox(height: 3),
        SelectableText(
          hash,
          style: TextStyle(
            fontSize: 12,
            fontFamily: 'monospace',
            color: textColor,
            fontWeight: FontWeight.w600,
          ),
        ),
      ],
    );
  }
}
