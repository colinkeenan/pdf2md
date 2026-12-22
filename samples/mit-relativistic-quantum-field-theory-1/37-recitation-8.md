[← Recitation 7](36-recitation-7.md) · [Contents](00-contents.md) · [Recitation 10 →](38-recitation-10.md)

---

# Recitation 8

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_rec08.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-recitation-8"></a>Recitation 8

**Wentao Cui**

**April 14, 2023**

</div>

<a id="01-vector-and-axial-symmetries"></a>

## 1 Vector and Axial Symmetries

### <a id="s-1-1-chiralty"></a>1.1 Chiralty

We work in the Weyl representation:

```math
\gamma^{0} = \begin{pmatrix} 0 & i \\ i & 0 \end{pmatrix} , \quad \gamma^{i} = \begin{pmatrix} 0 & - i\sigma^{i} \\ i\sigma^{i} & 0 \end{pmatrix} , \quad \gamma^{5} = \begin{pmatrix} 1 & 0 \\ 0 & - 1 \end{pmatrix}
```

Here $`\gamma^{5} = i\gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} \gamma^{4}`$, and satisfes

```math
( \gamma_{5} )^{\dagger} = \gamma_{5} , \quad \{ \gamma^{\mu} ,\gamma_{5} \} = 0
```

This representation is useful for the purpose of chirality, because $`\gamma^{5}`$ is diagonal. The +1 eigenspace corresponds to left-handed spinors $`\psi_{L}`$, spanned by Dirac spinors non-zero in the top 2 components. Similarly, the $`- 1`$ eigenspace corresponds to right-handed spinors $`\psi_{R}`$, spanned by Dirac spinors non-zero in the bottom 2 components. Therefore, we a Dirac spinor can be written as

```math
\psi = \begin{pmatrix} \psi_{L} \\ \psi_{R} \end{pmatrix}
```

Note that this is consistent with last recitation, where we have written the Dirac representation as the direct sum of left and right-handed Weyl representations:

Dirac $`= ( \tfrac{1}{2} , 0 ) \oplus ( 0 , \tfrac{1}{2} ) =`$ Weyl $`{}_{L} +`$ Weyl $`R`$<br>
An arbitrary Dirac spinor can be projected onto its left/right-handed subspaces via projection operators:

```math
P_{L} = \frac{1}{2} ( 1 + \gamma_{5} ) = \begin{pmatrix} 1 & 0 \\ 0 & 0 \end{pmatrix} , \quad P_{R} = \frac{1}{2} ( 1 - \gamma_{5} ) = \begin{pmatrix} 0 & 0 \\ 0 & 1 \end{pmatrix}
```

Because these are projectors, they satisfy:

```math
P_{L}^{2} = P_{L} , \quad P_{R}^{2} = P_{R} , \quad P_{L} P_{R} = P_{R} P_{L} = 0 , \quad P_{L} + P_{R} = 1
```

Slightly abusing notation by writing $`\psi_{L/R} = P_{L/R} \psi`$, some useful identities are:

```math
P_{L} \gamma^{\mu} = \gamma^{\mu} P_{R} , \quad P_{R} \gamma^{\mu} = \gamma^{\mu} P_{L} , \quad \bar{\psi}_{L} = \bar{\psi} P_{R} , \quad \bar{\psi}_{R} = \bar{\psi} P_{L}
```

These are very important in the Standard Model because it is a chiral theory: the particles mediating forces couple diferently to left and right-handed fermions.

<div align="right"><a href="pdf/mit8_323_s23_rec08.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_rec08.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a> <sup>1.2 Vector and Axial Transformations</sup>

Now consider the Lagrangian for a Dirac spinor,

```math
\mathcal{L} = - i \bar{\psi} ( {\partial\!\!\!/} - m ) \psi
```

This is invariant under the vector transformation $`\psi ( x ) \to e^{i\alpha} \psi ( x )`$. The conserved quantity is the vector current, $`j_{V}^{\mu} = \bar{\psi} \gamma^{\mu} \psi`$. From the decomposition above, we see that this rotates left and right-handed spinors in the same way:

```math
\psi_{L} \to e^{i\alpha} \psi_{L} , \quad \psi_{R} \to e^{i\alpha} \psi_{R}
```

We may also consider the axial transformation $`\psi ( x ) \to e^{i\alpha \gamma_{5}} \psi ( x )`$. This rotates left and right-handed spinors in opposite ways:

```math
\psi_{L} \to e^{i\alpha} \psi_{L} , \quad \psi_{R} \to e^{- i\alpha} \psi_{R}
```

Note that the a Dirac mass term $`m \bar{\psi} \psi`$ is not invariant under this transformation:

```math
m\bar{\psi}\psi \to m\psi^{\dagger}e^{-i\alpha\gamma_5}\gamma^0e^{i\alpha\gamma_5}\psi = m\psi^{\dagger}\gamma^0e^{2i\alpha(\gamma_5)^2}\psi = e^{2i\alpha}m\bar{\psi}\psi
```

Meanwhile, the kinetic term is invariant:

<!-- pdf2md:fix - i \bar{\psi} {\partial\!\!\!/} \psi \to - i\psi^{\dagger} e^{- i\alpha \gamma_{5}} \gamma^{0} {\partial\!\!\!/} e^{i\alpha \gamma_{5}} \psi = - i \bar{\psi} e^{i\alpha \gamma_{5}} {\partial\!\!\!/} e^{i\alpha \gamma_{5}} \psi = - i \bar{\psi} {\partial\!\!\!/} e^{- i\alpha \gamma_{5}} e^{i\alpha \gamma_{5}} \psi = - i \bar{\psi} {\partial\!\!\!/} \psi -->

```math
- i \bar{\psi} {\partial\!\!\!/} \psi \to - i\psi^{\dagger} e^{- i\alpha \gamma_{5}} \gamma^{0} {\partial\!\!\!/} e^{i\alpha \gamma_{5}} \psi = - i \bar{\psi} e^{i\alpha \gamma_{5}} {\partial\!\!\!/} e^{i\alpha \gamma_{5}} \psi = - i \bar{\psi} {\partial\!\!\!/} e^{- i\alpha \gamma_{5}} e^{i\alpha \gamma_{5}} \psi = - i \bar{\psi} {\partial\!\!\!/} \psi
```

Therefore, this is a symmetry of $`\mathcal{L}`$ only for a massless Dirac spinor $`m = 0`$. The conserved quantity is the vector current, $`j_{A}^{\mu} = \bar{\psi} \gamma^{\mu} \gamma_{5} \psi`$.

To shed more light on this, it is instructive to write the $`\mathcal{L}`$ in terms of $`\psi_{L}`$ and $`\psi_{R}`$:

<!-- pdf2md:fix \bar{\psi} {\partial\!\!\!/} \psi = \bar{\psi} {\partial\!\!\!/} ( P_{L} + P_{R} ) \psi = \bar{\psi} {\partial\!\!\!/} P_{L} P_{L} \psi + \bar{\psi} {\partial\!\!\!/} P_{R} P_{R} \psi = \bar{\psi} P_{R} {\partial\!\!\!/} P_{L} \psi + \bar{\psi} P_{L} {\partial\!\!\!/} P_{R} \psi = \bar{\psi}_{L} {\partial\!\!\!/} \psi_{L} + \bar{\psi}_{R} {\partial\!\!\!/} \psi_{R} -->

```math
\bar{\psi} {\partial\!\!\!/} \psi = \bar{\psi} {\partial\!\!\!/} ( P_{L} + P_{R} ) \psi = \bar{\psi} {\partial\!\!\!/} P_{L} P_{L} \psi + \bar{\psi} {\partial\!\!\!/} P_{R} P_{R} \psi = \bar{\psi} P_{R} {\partial\!\!\!/} P_{L} \psi + \bar{\psi} P_{L} {\partial\!\!\!/} P_{R} \psi = \bar{\psi}_{L} {\partial\!\!\!/} \psi_{L} + \bar{\psi}_{R} {\partial\!\!\!/} \psi_{R}
```

```math
m \bar{\psi} \psi = \bar{\psi} ( P_{L} + P_{R} ) \psi = \bar{\psi} P_{L} P_{L} \psi + \bar{\psi} P_{R} P_{R} \psi = \bar{\psi}_{R} \psi_{L} + \bar{\psi}_{L} \psi_{R}
```

The kinetic term decomposes into a kinetic term for $`\psi_{L}`$ and a kinetic term for $`\psi_{R}`$. The mass term couples the left and right-handed Weyl spinors. When $`m = 0`$ the theory becomes decoupled, and the Dirac Lagrangian reduces to a free $`\psi_{L}`$ and free $`\psi_{R}`$.

How now, do the vector and axial symmeties manifest? The massless Lagrangian $`\mathcal{L} = - i ( \bar{\psi}_{L} {\partial\!\!\!/} \psi_{L} + \bar{\psi}_{R} {\partial\!\!\!/} \psi_{R} )`$ has the symmetries $`\psi_{L} \to e^{i\alpha_{L}} \psi_{L}`$, and $`\psi_{R} \to e^{i\alpha_{L}} \psi_{R}`$, where we rotate the left spinor by $`\alpha_{L}`$, and the right by $`\alpha_{R}`$ independently. Equivalently, we may rotate left/right by the same $`e^{i\alpha_{V}}`$, or by opposites $`e^{\pm \alpha_{A}}`$. These are the vector and axial symmetries. The coupling term $`m ( \bar{\psi}_{L} \psi_{R} + \bar{\psi}_{R} \psi_{L} )`$ is not invariant if we rotate $`\psi_{L,R}`$ diferently.

### <a id="s-1-3-the-chiral-anomaly"></a>1.3 The Chiral Anomaly

The moral of the previous section is that the Lagrangian for a massless Dirac fermion enjoys the vector and axial symmetries. Noethers theorem tells us that the corresponding currents are conserved:

```math
\partial_{\mu} j_{V}^{\mu} = \partial_{\mu} j_{A}^{\mu} = 0
```

However, this symmetry is broken when we quantize the theory: if we couple a massless Dirac fermion to an EM feld, we fnd that the Noether current is not conserved:

```math
\partial_{\mu} j_{A}^{0} = \frac{\alpha}{4 \pi} e^{\mu \nu \rho \sigma} F_{\mu \nu} F_{\rho \sigma} = \frac{\alpha}{4 \pi} F \wedge F
```

<div align="right"><a href="pdf/mit8_323_s23_rec08.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_rec08.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

Here $`F^{\mu \nu} = \partial_{\mu} A_{\nu} - \partial_{\nu} A_{\mu}`$ is the electromagnetic feld strength, which may be familiar to you from your undergraduate EM class.

Generally, an anomaly is a symmetry of a classical theory, which is not a symmetry of the corresponding quantum theory. The one we have just seen is called the chiral or Adler-Bell-Jackiw anomaly. It is responsible for much physics, such as the very short lifetime of the neutral pion, by mediating the would-

```math
\begin{array}{ll}
\text{ be } - \text{ forbidden } \text{ process } \pi & {}^{0} \to \gamma \gamma . \\ 
\text{Where does Noether’s} & \text{theorem break down? The anomaly is easiest to see using the path-integral, which} \\ 
\text{is the central object in} & \text{a quantum theory. We can write} \\ 
\end{array}
```

```math
Z = \int D\psi D \bar{\psi} e^{iS [ \bar{\psi} ,\psi ]} = \int D\psi^{\prime} D \bar{\psi}^{\prime} e^{iS [ \bar{\psi}^{\prime} ,\psi^{\prime} ]}
```

Given a symmetry of the action $`( \psi , \bar{\psi} ) \to ( \psi^{\prime} , \bar{\psi}^{\prime} )`$, the Lagrangian density must change by only a total derivative (i.e. a surface term):

```math
iS [ \psi^{\prime} , \bar{\psi}^{\prime} ] = iS [ \psi , \bar{\psi} ] + \int d^{4} x\partial_{\mu} j_{A}^{\mu} ( x )
```

Noether’s procedure shows how to construct $`j_{A}^{\mu}`$ such that $`\partial_{\mu} j_{A}^{\mu} ( x ) = 0`$. However, this is predicated on the assumption that the path-integral measure is invariant under our symmetry, $`D\psi^{\prime} D \bar{\psi}^{\prime} = D\psi D \bar{\psi}`$. In general this is not true. Instead,

```math
D\psi'D\bar{\psi}' = D\psi D\bar{\psi}\det\Delta^{-1} = D\psi D\bar{\psi}e^{\ln\det\Delta^{-1}} = D\psi D\bar{\psi}e^{\operatorname{Tr}\ln\Delta^{-1}} = D\psi D\bar{\psi}e^{-\int d^4x\ln\Delta}
```

Putting everything together, we have

```math
\int D\psi D \bar{\psi} e^{iS [ \bar{\psi} ,\psi ]} = \int D\psi^{\prime} D \bar{\psi}^{\prime} e^{iS [ \bar{\psi}^{\prime} ,\psi^{\prime} ]}
```

```math
= \int D\psi D \bar{\psi} e^{- \int d^{4} x \ln \Delta} e^{iS [ \psi , \bar{\psi} ] + \int d^{4} x\partial_{\mu} j_{A}^{\mu} ( x )}
```

```math
= \int D\psi D \bar{\psi} e^{iS [ \psi , \bar{\psi} ]} e^{\int d^{4} x ( \partial_{\mu} j_{A}^{\mu} ( x ) - \ln \Delta )}
```

For these to be equal, we must have that

```math
\partial_{\mu} j_{A}^{\mu} = \ln \Delta
```

That is, the current $`j_{A}^{\mu}`$ is no longer conserved.

<a id="02-weyl-dirac-majorana"></a>

## 2 Weyl, Dirac, Majorana

Moved to next time.


---

[← Recitation 7](36-recitation-7.md) · [Contents](00-contents.md) · [Recitation 10 →](38-recitation-10.md)
