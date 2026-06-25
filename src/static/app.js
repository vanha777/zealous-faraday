document.addEventListener('DOMContentLoaded', () => {
  // 1. COPY TO CLIPBOARD HELPER
  const copyButtons = document.querySelectorAll('.btn-copy');
  copyButtons.forEach(btn => {
    btn.addEventListener('click', async (e) => {
      e.preventDefault();
      const targetId = btn.getAttribute('data-target');
      const input = document.getElementById(targetId);
      if (input) {
        try {
          await navigator.clipboard.writeText(input.value);
          
          // Visual success indication
          const originalIcon = btn.innerHTML;
          btn.innerHTML = '<span class="material-symbols-outlined" style="color: var(--color-success)">check</span>';
          setTimeout(() => {
            btn.innerHTML = originalIcon;
          }, 2000);
        } catch (err) {
          console.error('Failed to copy text: ', err);
        }
      }
    });
  });

  // 2. FILE UPLOAD SELECTORS SCRIPT
  const fileInputs = document.querySelectorAll('.file-input-hidden');
  fileInputs.forEach(input => {
    input.addEventListener('change', (e) => {
      const zoneId = input.getAttribute('data-zone');
      const zone = document.getElementById(zoneId);
      if (zone) {
        if (input.files && input.files[0]) {
          zone.classList.add('selected');
          const title = zone.querySelector('.upload-title');
          if (title) {
            title.textContent = input.files[0].name;
          }
          const subtitle = zone.querySelector('.upload-subtitle');
          if (subtitle) {
            const sizeKB = Math.round(input.files[0].size / 1024);
            subtitle.textContent = `${sizeKB} KB - click to change`;
          }
        }
      }
    });
  });

  // 3. MULTI-SELECT FIELDS HELPER (APPLICATIONS FORM)
  const multiselectCards = document.querySelectorAll('.multiselect-card');
  multiselectCards.forEach(card => {
    card.addEventListener('click', () => {
      card.classList.toggle('selected');
      const value = card.getAttribute('data-value');
      const targetInputId = card.getAttribute('data-target');
      const hiddenInput = document.getElementById(targetInputId);
      
      if (hiddenInput) {
        let currentValues = hiddenInput.value ? hiddenInput.value.split(',') : [];
        if (currentValues.includes(value)) {
          currentValues = currentValues.filter(v => v !== value);
        } else {
          currentValues.push(value);
        }
        hiddenInput.value = currentValues.join(',');
      }
    });
  });

  // 4. MULTI-STEP WIZARD (APPLICATIONS FORM)
  const wizardForm = document.getElementById('rental-application-form');
  if (wizardForm) {
    let currentStep = 1;
    const totalSteps = 4;

    const steps = document.querySelectorAll('.wizard-step');
    const stepContents = document.querySelectorAll('.step-content');
    const nextBtn = document.getElementById('btn-next-step');
    const prevBtn = document.getElementById('btn-prev-step');
    const submitBtn = document.getElementById('btn-submit-application');

    function updateWizardUI() {
      // Toggle contents
      stepContents.forEach(content => {
        const stepNum = parseInt(content.getAttribute('data-step'));
        if (stepNum === currentStep) {
          content.style.display = 'block';
        } else {
          content.style.display = 'none';
        }
      });

      // Toggle steps indicator style
      steps.forEach(step => {
        const stepNum = parseInt(step.getAttribute('data-step'));
        step.classList.remove('active', 'completed');
        if (stepNum === currentStep) {
          step.classList.add('active');
        } else if (stepNum < currentStep) {
          step.classList.add('completed');
        }
      });

      // Toggle buttons
      if (currentStep === 1) {
        prevBtn.style.display = 'none';
      } else {
        prevBtn.style.display = 'inline-flex';
      }

      if (currentStep === totalSteps) {
        nextBtn.style.display = 'none';
        submitBtn.style.display = 'inline-flex';
      } else {
        nextBtn.style.display = 'inline-flex';
        submitBtn.style.display = 'none';
      }
      
      window.scrollTo(0, 0);
    }

    function validateCurrentStep() {
      const currentPanel = document.querySelector(`.step-content[data-step="${currentStep}"]`);
      if (!currentPanel) return true;
      
      const requiredInputs = currentPanel.querySelectorAll('[required]');
      let isValid = true;
      
      // Clear previous error styles
      currentPanel.querySelectorAll('.form-group').forEach(group => {
        const errLabel = group.querySelector('.error-label');
        if (errLabel) errLabel.remove();
        group.querySelector('.form-input, .form-select')?.style.setProperty('border-color', '');
      });

      requiredInputs.forEach(input => {
        if (!input.value.trim()) {
          isValid = false;
          input.style.setProperty('border-color', 'var(--color-error)');
          
          const group = input.closest('.form-group');
          if (group) {
            const err = document.createElement('span');
            err.className = 'error-label';
            err.style.color = 'var(--color-error)';
            err.style.fontSize = '10px';
            err.style.marginTop = '4px';
            err.style.fontWeight = 'bold';
            err.textContent = 'This field is required';
            group.appendChild(err);
          }
        }
      });
      
      return isValid;
    }

    if (nextBtn) {
      nextBtn.addEventListener('click', (e) => {
        e.preventDefault();
        if (validateCurrentStep()) {
          if (currentStep < totalSteps) {
            currentStep++;
            updateWizardUI();
          }
        }
      });
    }

    if (prevBtn) {
      prevBtn.addEventListener('click', (e) => {
        e.preventDefault();
        if (currentStep > 1) {
          currentStep--;
          updateWizardUI();
        }
      });
    }

    // Populate review summary values dynamically from inputs before showing step 4
    if (nextBtn) {
      nextBtn.addEventListener('click', () => {
        if (currentStep === 4) {
          // Fill text values in Step 4 from Step 1-3 inputs
          const mappings = {
            'review-first-name': 'firstName',
            'review-last-name': 'lastName',
            'review-email': 'email',
            'review-phone': 'phone',
            'review-move-in': 'moveInDate',
            'review-length': 'lengthOfStay',
            'review-occupation': 'occupation',
            'review-employer': 'employerName',
            'review-smoking': 'smoking',
            'review-pets': 'pets',
            'review-rental': 'rentalExperience'
          };
          
          Object.entries(mappings).forEach(([targetId, sourceName]) => {
            const destEl = document.getElementById(targetId);
            const srcEl = document.querySelector(`[name="${sourceName}"]`);
            if (destEl && srcEl) {
              let displayVal = srcEl.value || 'N/A';
              if (srcEl.tagName === 'SELECT') {
                displayVal = srcEl.options[srcEl.selectedIndex]?.text || displayVal;
              }
              destEl.textContent = displayVal;
            }
          });
        }
      });
    }
  }

  // 5. MODAL CLOSE/OPEN CONTROLLER
  const modalOverlays = document.querySelectorAll('.dialog-overlay');
  modalOverlays.forEach(overlay => {
    overlay.addEventListener('click', (e) => {
      if (e.target === overlay) {
        overlay.classList.remove('open');
      }
    });

    const closeBtn = overlay.querySelector('.close-dialog');
    if (closeBtn) {
      closeBtn.addEventListener('click', (e) => {
        e.preventDefault();
        overlay.classList.remove('open');
      });
    }
  });

  const openTriggers = document.querySelectorAll('[data-open-dialog]');
  openTriggers.forEach(trigger => {
    trigger.addEventListener('click', (e) => {
      e.preventDefault();
      const dialogId = trigger.getAttribute('data-open-dialog');
      const dialog = document.getElementById(dialogId);
      if (dialog) {
        dialog.classList.add('open');
      }
    });
  });
});
