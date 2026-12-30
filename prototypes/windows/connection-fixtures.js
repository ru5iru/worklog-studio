/* Authoring-time prepared account outcomes; no runtime mutation logic. */
window.prototypeConnectionFixtures = {
  "snapshots": {
    "normal": [
      [
        "work",
        "Connected"
      ],
      [
        "personal",
        "Connected"
      ]
    ],
    "personal-disconnected": [
      [
        "work",
        "Connected"
      ],
      [
        "personal",
        "Disconnected"
      ]
    ],
    "work-disconnected": [
      [
        "work",
        "Disconnected"
      ],
      [
        "personal",
        "Connected"
      ]
    ],
    "work-personal-disconnected": [
      [
        "work",
        "Disconnected"
      ],
      [
        "personal",
        "Disconnected"
      ]
    ],
    "added": [
      [
        "work",
        "Connected"
      ],
      [
        "personal",
        "Connected"
      ],
      [
        "client",
        "Connected"
      ]
    ],
    "client-disconnected": [
      [
        "work",
        "Connected"
      ],
      [
        "personal",
        "Connected"
      ],
      [
        "client",
        "Disconnected"
      ]
    ],
    "added-personal-disconnected": [
      [
        "work",
        "Connected"
      ],
      [
        "personal",
        "Disconnected"
      ],
      [
        "client",
        "Connected"
      ]
    ],
    "added-personal-client-disconnected": [
      [
        "work",
        "Connected"
      ],
      [
        "personal",
        "Disconnected"
      ],
      [
        "client",
        "Disconnected"
      ]
    ],
    "added-work-disconnected": [
      [
        "work",
        "Disconnected"
      ],
      [
        "personal",
        "Connected"
      ],
      [
        "client",
        "Connected"
      ]
    ],
    "added-work-client-disconnected": [
      [
        "work",
        "Disconnected"
      ],
      [
        "personal",
        "Connected"
      ],
      [
        "client",
        "Disconnected"
      ]
    ],
    "added-work-personal-disconnected": [
      [
        "work",
        "Disconnected"
      ],
      [
        "personal",
        "Disconnected"
      ],
      [
        "client",
        "Connected"
      ]
    ],
    "added-work-personal-client-disconnected": [
      [
        "work",
        "Disconnected"
      ],
      [
        "personal",
        "Disconnected"
      ],
      [
        "client",
        "Disconnected"
      ]
    ],
    "empty": [],
    "client-only": [
      [
        "client",
        "Connected"
      ]
    ],
    "client-only-disconnected": [
      [
        "client",
        "Disconnected"
      ]
    ]
  },
  "disconnect": {
    "normal": {
      "work": "work-disconnected",
      "personal": "personal-disconnected"
    },
    "personal-disconnected": {
      "work": "work-personal-disconnected",
      "personal": "personal-disconnected"
    },
    "work-disconnected": {
      "work": "work-disconnected",
      "personal": "work-personal-disconnected"
    },
    "work-personal-disconnected": {
      "work": "work-personal-disconnected",
      "personal": "work-personal-disconnected"
    },
    "added": {
      "work": "added-work-disconnected",
      "personal": "added-personal-disconnected",
      "client": "client-disconnected"
    },
    "client-disconnected": {
      "work": "added-work-client-disconnected",
      "personal": "added-personal-client-disconnected",
      "client": "client-disconnected"
    },
    "added-personal-disconnected": {
      "work": "added-work-personal-disconnected",
      "personal": "added-personal-disconnected",
      "client": "added-personal-client-disconnected"
    },
    "added-personal-client-disconnected": {
      "work": "added-work-personal-client-disconnected",
      "personal": "added-personal-client-disconnected",
      "client": "added-personal-client-disconnected"
    },
    "added-work-disconnected": {
      "work": "added-work-disconnected",
      "personal": "added-work-personal-disconnected",
      "client": "added-work-client-disconnected"
    },
    "added-work-client-disconnected": {
      "work": "added-work-client-disconnected",
      "personal": "added-work-personal-client-disconnected",
      "client": "added-work-client-disconnected"
    },
    "added-work-personal-disconnected": {
      "work": "added-work-personal-disconnected",
      "personal": "added-work-personal-disconnected",
      "client": "added-work-personal-client-disconnected"
    },
    "added-work-personal-client-disconnected": {
      "work": "added-work-personal-client-disconnected",
      "personal": "added-work-personal-client-disconnected",
      "client": "added-work-personal-client-disconnected"
    },
    "empty": {},
    "client-only": {
      "client": "client-only-disconnected"
    },
    "client-only-disconnected": {
      "client": "client-only-disconnected"
    }
  },
  "connect": {
    "normal": {
      "work": "normal",
      "personal": "normal"
    },
    "personal-disconnected": {
      "work": "personal-disconnected",
      "personal": "normal"
    },
    "work-disconnected": {
      "work": "normal",
      "personal": "work-disconnected"
    },
    "work-personal-disconnected": {
      "work": "personal-disconnected",
      "personal": "work-disconnected"
    },
    "added": {
      "work": "added",
      "personal": "added",
      "client": "added"
    },
    "client-disconnected": {
      "work": "client-disconnected",
      "personal": "client-disconnected",
      "client": "added"
    },
    "added-personal-disconnected": {
      "work": "added-personal-disconnected",
      "personal": "added",
      "client": "added-personal-disconnected"
    },
    "added-personal-client-disconnected": {
      "work": "added-personal-client-disconnected",
      "personal": "client-disconnected",
      "client": "added-personal-disconnected"
    },
    "added-work-disconnected": {
      "work": "added",
      "personal": "added-work-disconnected",
      "client": "added-work-disconnected"
    },
    "added-work-client-disconnected": {
      "work": "client-disconnected",
      "personal": "added-work-client-disconnected",
      "client": "added-work-disconnected"
    },
    "added-work-personal-disconnected": {
      "work": "added-personal-disconnected",
      "personal": "added-work-disconnected",
      "client": "added-work-personal-disconnected"
    },
    "added-work-personal-client-disconnected": {
      "work": "added-personal-client-disconnected",
      "personal": "added-work-client-disconnected",
      "client": "added-work-personal-disconnected"
    },
    "empty": {},
    "client-only": {
      "client": "client-only"
    },
    "client-only-disconnected": {
      "client": "client-only"
    }
  },
  "addVerification": {
    "normal": "verified",
    "personal-disconnected": "verified",
    "work-disconnected": "verified",
    "work-personal-disconnected": "verified",
    "added": "duplicate",
    "client-disconnected": "duplicate",
    "added-personal-disconnected": "duplicate",
    "added-personal-client-disconnected": "duplicate",
    "added-work-disconnected": "duplicate",
    "added-work-client-disconnected": "duplicate",
    "added-work-personal-disconnected": "duplicate",
    "added-work-personal-client-disconnected": "duplicate",
    "empty": "verified",
    "client-only": "duplicate",
    "client-only-disconnected": "duplicate"
  },
  "duplicateTarget": {
    "normal": "work",
    "personal-disconnected": "work",
    "work-disconnected": "work",
    "work-personal-disconnected": "work",
    "added": "client",
    "client-disconnected": "client",
    "added-personal-disconnected": "client",
    "added-personal-client-disconnected": "client",
    "added-work-disconnected": "client",
    "added-work-client-disconnected": "client",
    "added-work-personal-disconnected": "client",
    "added-work-personal-client-disconnected": "client",
    "empty": null,
    "client-only": "client",
    "client-only-disconnected": "client"
  },
  "addResults": {
    "normal": "added",
    "personal-disconnected": "added-personal-disconnected",
    "work-disconnected": "added-work-disconnected",
    "work-personal-disconnected": "added-work-personal-disconnected",
    "added": "added",
    "client-disconnected": "client-disconnected",
    "added-personal-disconnected": "added-personal-disconnected",
    "added-personal-client-disconnected": "added-personal-client-disconnected",
    "added-work-disconnected": "added-work-disconnected",
    "added-work-client-disconnected": "added-work-client-disconnected",
    "added-work-personal-disconnected": "added-work-personal-disconnected",
    "added-work-personal-client-disconnected": "added-work-personal-client-disconnected",
    "empty": "client-only",
    "client-only": "client-only",
    "client-only-disconnected": "client-only-disconnected"
  }
};
