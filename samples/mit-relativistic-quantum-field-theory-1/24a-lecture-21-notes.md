<!-- pdf2md:added -->
[← Lecture 20 Notes](23a-lecture-20-notes.md) · [Contents](00-contents.md) · [Lecture 21: transcript](24-lecture-21-quantum-maxwell-theory-continued.md) · [Lecture 22 Notes →](25a-lecture-22-notes.md)

---

# Lecture 21 Notes

<sup>Lecture 21 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=lpR4my-qfQA), the text between them is rewritten from the [transcript](24-lecture-21-quantum-maxwell-theory-continued.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-21-apr-26-2023"></a>Lecture 21 (Apr. 26, 2023)

_Canonical quantization of the Maxwell theory in the Lorentz gauge: polarization vectors, negative-norm states, the physical Hilbert space. Path integral quantization: the kernel that cannot be inverted, gauge fixing and the Faddeev–Popov trick, the Feynman propagator of the Maxwell field in the Lorentz gauge._

<a id="s-21-1"></a>

## 21.1 Recap: The Action for the Lorentz Gauge

<sup>[▶ 0:10](https://www.youtube.com/watch?v=lpR4my-qfQA&t=10s)</sup>

Last time, we started to quantize the Maxwell theory in the Lorentz gauge. In the Lorentz gauge we consider the action with Lagrangian density

<a id="eq-21.1"></a>

```math
\mathcal{L} = - \frac{1}{4} F_{\mu \nu} F^{\mu \nu} - \frac{\xi}{2} ( \partial_{\mu} A^{\mu} )^{2} . \qquad \text{(21.1)}
```

We showed that the Lorentz gauge can be ensured from this action: its equations of motion lead to

<a id="eq-21.2"></a>

```math
\partial^{2} ( \partial_{\mu} A^{\mu} ) = 0 , \qquad \text{(21.2)}
```

and one only has to make sure that the boundary conditions are such that the solution of this equation is $`\partial_{\mu} A^{\mu} = 0`$.

The action is particularly simple for $`\xi = 1`$, in which case

<a id="eq-21.3"></a>

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} A_{\nu} \, \partial^{\mu} A^{\nu} . \qquad \text{(21.3)}
```

This is as if we just had four decoupled massless scalar fields, and the equation of motion is very simple too. So we can proceed by copying our earlier results for the massless scalar, treating each $`A_{\mu}`$ as a massless scalar. For example, the canonical momentum conjugate to $`A_{\mu}`$ is just

<a id="eq-21.4"></a>

```math
\pi_{\mu} = \dot{A}_{\mu} . \qquad \text{(21.4)}
```

<a id="s-21-2"></a>

## 21.2 Canonical Quantization in the Lorentz Gauge

<sup>[▶ 2:10](https://www.youtube.com/watch?v=lpR4my-qfQA&t=130s)</sup>

**21.2.1 Commutation Relations and Mode Expansion**

The canonical quantization condition is

<a id="eq-21.5"></a>

```math
[ A_{\mu} ( t , \vec{x} ) , \pi^{\nu} ( t , \vec{x}' ) ] = i \, \delta_{\mu}^{\nu} \, \delta^{( 3 )} ( \vec{x} - \vec{x}' ) . \qquad \text{(21.5)}
```

We can also write down straightforwardly the operator expansion of $`A_{\mu}`$. There are four fields. Instead of writing them as four massless scalars, we introduce polarization vectors, as we did before for the Coulomb gauge. Since $`A_{\mu}`$ has four components, there are four possible polarizations:

<a id="eq-21.6"></a>

```math
A_{\mu} ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \sum_{\alpha = 0}^{3} \left[ \varepsilon_{\mu}^{( \alpha )} \, a_{\vec{k}}^{( \alpha )} \, e^{i k \cdot x} + \left( \varepsilon_{\mu}^{( \alpha )} \right)^{*} \left( a_{\vec{k}}^{( \alpha )} \right)^{\dagger} e^{- i k \cdot x} \right] . \qquad \text{(21.6)}
```

Here $`\varepsilon_{\mu}^{( \alpha )}`$, $`\alpha = 0 , 1 , 2 , 3`$, are four **polarization vectors**. One could simply choose $`( 1 , 0 , 0 , 0 )`$, $`( 0 , 1 , 0 , 0 )`$ and so on, and then [(21.6)](#eq-21.6) is just four decoupled scalars; introducing polarization vectors allows us to write the expansion in a more general way.

**21.2.2 Polarization Vectors**

<sup>[▶ 4:40](https://www.youtube.com/watch?v=lpR4my-qfQA&t=280s)</sup>

We normally pick the zeroth polarization vector along the time direction, and the third one along the direction of the spatial momentum:

<a id="eq-21.7"></a>

```math
\varepsilon_{\mu}^{( 0 )} = ( 1 , \vec{0} ) , \qquad \varepsilon_{\mu}^{( 3 )} = \left( 0 , \frac{\vec{k}}{| \vec{k} |} \right) , \qquad k^{\mu} = ( | \vec{k} | , \vec{k} ) . \qquad \text{(21.7)}
```

Because the field is massless, the zeroth component of $`k^{\mu}`$ is just the magnitude of $`\vec{k}`$. The remaining two we take to be orthogonal to the momentum,

<a id="eq-21.8"></a>

```math
\varepsilon_{\mu}^{( 1 , 2 )} \, k^{\mu} = 0 . \qquad \text{(21.8)}
```

These are called the **transverse polarizations**. We also take them to be orthogonal to $`\varepsilon^{( 0 )}`$, which means that their time component is zero; then [(21.8)](#eq-21.8) says that they are orthogonal to the spatial momentum.

We take all four to be orthogonal to each other and normalized,

<a id="eq-21.9"></a>

```math
\varepsilon_{\mu}^{( \alpha )} \, \varepsilon_{\nu}^{( \beta )} \, \eta^{\mu \nu} = \eta^{\alpha \beta} \qquad \text{(orthonormal)} , \qquad \text{(21.9)}
```

and then they are also complete: summing over $`\alpha`$ and $`\beta`$ gives back $`\eta_{\mu \nu}`$,

<a id="eq-21.10"></a>

```math
\varepsilon_{\mu}^{( \alpha )} \, \varepsilon_{\nu}^{( \beta )} \, \eta_{\alpha \beta} = \eta_{\mu \nu} \qquad \text{(completeness)} . \qquad \text{(21.10)}
```

They form a complete basis: any Lorentz vector can be expanded in terms of them.

> [!NOTE]
> **Note by Claude.** On the board the right-hand side of [(21.9)](#eq-21.9) looks like $`\delta^{\alpha \beta}`$. It has to be $`\eta^{\alpha \beta}`$: for $`\varepsilon_{\mu}^{( 0 )} = ( 1 , \vec{0} )`$ the left-hand side is $`\eta^{0 0} = - 1`$. With $`\eta^{\alpha \beta}`$ the relation agrees with the completeness relation [(21.10)](#eq-21.10) and gives the $`\eta^{\alpha \beta}`$ in the commutator [(21.12)](#eq-21.12), which the lecture stresses below ("here we have $`\eta^{\alpha \beta}`$").

If we take $`\vec{k}`$ along the $`z`$-direction, $`\vec{k} \propto \vec{e}_{z}`$, the simplest choice is

<a id="eq-21.11"></a>

```math
\varepsilon_{\mu}^{( 0 )} = \begin{pmatrix} 1 \\ 0 \\ 0 \\ 0 \end{pmatrix} , \qquad \varepsilon_{\mu}^{( 1 )} = \begin{pmatrix} 0 \\ 1 \\ 0 \\ 0 \end{pmatrix} , \qquad \varepsilon_{\mu}^{( 2 )} = \begin{pmatrix} 0 \\ 0 \\ 1 \\ 0 \end{pmatrix} , \qquad \varepsilon_{\mu}^{( 3 )} = \begin{pmatrix} 0 \\ 0 \\ 0 \\ 1 \end{pmatrix} . \qquad \text{(21.11)}
```

One can also consider more general polarizations.

**21.2.3 Oscillators, Vacuum and the Big Hilbert Space**

<sup>[▶ 8:40](https://www.youtube.com/watch?v=lpR4my-qfQA&t=520s)</sup>

Now we plug the expansion [(21.6)](#eq-21.6) into the commutation relation [(21.5)](#eq-21.5), as we did for the scalar. This is straightforward and gives the commutation relations of the $`a`$'s,

<a id="eq-21.12"></a>

```math
\left[ a_{\vec{k}}^{( \alpha )} , \left( a_{\vec{k}'}^{( \beta )} \right)^{\dagger} \right] = \eta^{\alpha \beta} \, ( 2 \pi )^{3} \, \delta^{( 3 )} ( \vec{k} - \vec{k}' ) , \qquad \text{(21.12)}
```

and the rest of the commutators are all zero. We then define the vacuum $`| 0 \rangle`$ as the state annihilated by all of them,

<a id="eq-21.13"></a>

```math
a_{\vec{k}}^{( \alpha )} | 0 \rangle = 0 \qquad \forall \, \alpha , \vec{k} , \qquad \text{(21.13)}
```

and introduce the Hilbert space

<a id="eq-21.14"></a>

```math
\mathscr{H}_{\text{big}} = \left\{ \, | \psi \rangle \ \text{built by acting} \ \left( a_{\vec{k}}^{( \alpha )} \right)^{\dagger} \text{'s on} \ | 0 \rangle \, \right\} . \qquad \text{(21.14)}
```

One acts with an arbitrary number of creation operators on $`| 0 \rangle`$. We call this Hilbert space "big"; the reason will become clear below.

<a id="s-21-3"></a>

## 21.3 Problems: Too Many Degrees of Freedom, Negative Norm

<sup>[▶ 11:10](https://www.youtube.com/watch?v=lpR4my-qfQA&t=670s)</sup>

This all seems fine. But it cannot be right: the Maxwell theory has only two transverse degrees of freedom, and here we have four. Indeed there are problems.

1. **We have four massless degrees of freedom, two too many.** We know that there should be only two.

2. **The commutator of $`a_{\vec{k}}^{( 0 )}`$.** In [(21.10)](#eq-21.10) and [(21.12)](#eq-21.12) we have $`\eta_{\mu \nu}`$ and $`\eta^{\alpha \beta}`$; this just follows from Lorentz covariance. But the $`\eta^{\alpha \beta}`$ is problematic. For the zeroth polarization,

<a id="eq-21.15"></a>

```math
\left[ a_{\vec{k}}^{( 0 )} , \left( a_{\vec{k}'}^{( 0 )} \right)^{\dagger} \right] = - ( 2 \pi )^{3} \, \delta^{( 3 )} ( \vec{k} - \vec{k}' ) , \qquad \text{(21.15)}
```

with a minus sign. We create particles by acting with the creation operators on the vacuum,

<a id="eq-21.16"></a>

```math
| \vec{k} , \varepsilon^{( \alpha )} \rangle \propto \left( a_{\vec{k}}^{( \alpha )} \right)^{\dagger} | 0 \rangle , \qquad \text{(21.16)}
```

which creates a particle with polarization $`\varepsilon_{\mu}^{( \alpha )}`$. Because of the minus sign in [(21.15)](#eq-21.15), the overlap of two states with the zeroth polarization is

<a id="eq-21.17"></a>

```math
\langle \vec{k} , \varepsilon^{( 0 )} | \vec{k}' , \varepsilon^{( 0 )} \rangle \propto - ( 2 \pi )^{3} \, \delta^{( 3 )} ( \vec{k} - \vec{k}' ) < 0 . \qquad \text{(21.17)}
```

These states have **negative norm**.

This is actually a good sign. It is another way to see that we have too many degrees of freedom: not all of the degrees of freedom here can be physical. The states that some of them create have negative norm, so they cannot correspond to genuine physical states.

<a id="s-21-4"></a>

## 21.4 From the Big Hilbert Space to the Physical One

<sup>[▶ 15:30](https://www.youtube.com/watch?v=lpR4my-qfQA&t=930s)</sup>

These problems should not worry us, because what we have done so far is to quantize the theory [(21.3)](#eq-21.3), and that theory is not the Maxwell theory. To get the Maxwell theory, there are two more things to do:

1. ensure the gauge condition $`\partial_{\mu} A^{\mu} = 0`$, since we have not yet fixed the gauge;
2. fix the residual gauge freedom: as mentioned before, after fixing the Lorentz gauge there are still residual gauge degrees of freedom left.

When this is done, one gets the physical Hilbert space $`\mathscr{H}_{\text{phys}}`$, and it contains indeed only two transverse massless degrees of freedom; the other two have been got rid of.

In past years these procedures were described in detail in class, but that did not have a very good effect. They are now in [problem set 11](59-problem-set-11.md), which works better: it forces you to go through the two steps and to think them through. They are not difficult technically, but one needs to think carefully. Here we only make some comments.

**Coulomb gauge versus Lorentz gauge.** Recall that in the Coulomb gauge we imposed the condition

<a id="eq-21.18"></a>

```math
\nabla \cdot \vec{A} = 0 \qquad \text{(21.18)}
```

classically as part of the equations of motion. We solved it: the $`\vec{A}`$ that satisfies it is the transverse $`\vec{A}`$. Since it is imposed classically as part of the equations of motion, quantum mechanically it becomes an **operator equation**, which we impose on the operators.

In the Lorentz gauge we **cannot impose $`\partial_{\mu} A^{\mu} = 0`$ as an operator equation**. The equation of motion [(21.2)](#eq-21.2) already almost implies that $`\partial_{\mu} A^{\mu}`$ is zero; classically we only have to impose boundary conditions to ensure that [(21.2)](#eq-21.2) has only the solution $`\partial_{\mu} A^{\mu} = 0`$. We do not impose the gauge condition as a separate equation, only through boundary conditions. Quantum mechanically, this implies that we cannot impose it as an operator equation; indeed, you will show in the problem set that this would be inconsistent.

What, then, corresponds at the quantum level to imposing a boundary condition classically? A boundary condition limits the possible configurations one can have. At the quantum level this corresponds to a restriction on the **states**. The right thing to do turns out to be to impose a condition of this kind on the states: to require the physical states to be annihilated by something like $`\partial_{\mu} A^{\mu}`$. But the story is more subtle than that. If one just requires the states to be annihilated by $`\partial_{\mu} A^{\mu}`$ itself, it does not work; one has to be a little more careful. The fun is in the problem set.

What happens in the two steps is this:

1. Once the condition is properly imposed on the states, the **negative-norm states are eliminated**.
2. After that, the Hilbert space still contains states of **zero norm**. Fixing the residual gauge freedom **eliminates the zero-norm states**, and what is left is the physical Hilbert space.

In the Coulomb gauge everything was just like harmonic oscillators and there were no zero-norm states, because there the gauge is fixed completely. Here the gauge is not fixed completely, so even after the negative-norm states are eliminated there are zero-norm states; they correspond to the remaining gauge freedom.

From the questions:

- Classically it does not matter whether $`\partial_{\mu} A^{\mu} = 0`$ is imposed as an equation or ensured by boundary conditions. Quantum mechanically it does: imposed as an operator equation, it is incompatible with the canonical quantization condition [(21.5)](#eq-21.5), as you show in the problem set.
- If we simply had four massless scalar fields, there would be no negative-norm or zero-norm states. So where do they come from here? The key is that in [(21.3)](#eq-21.3) the two $`A`$'s are contracted with the Lorentzian metric, $`- \tfrac{1}{2} \partial_{\mu} A_{\nu} \, \partial^{\mu} A^{\nu} = \tfrac{1}{2} \partial_{\mu} A_{0} \, \partial^{\mu} A_{0} - \tfrac{1}{2} \partial_{\mu} A_{i} \, \partial^{\mu} A_{i}`$: the zeroth component has the opposite sign to a standard massless scalar field. These are not four ordinary massless scalars. One cannot just change the sign of that component, because of Lorentz symmetry: Lorentz symmetry forces one of the four to have the wrong sign when the Maxwell theory is reduced to four massless scalars. This wrong sign is related to the wrong sign in [(21.15)](#eq-21.15); it is the same Lorentz covariance that puts $`\eta^{\alpha \beta}`$ rather than $`\delta^{\alpha \beta}`$ into [(21.12)](#eq-21.12).

This concludes our discussion of the canonical quantization of the Maxwell theory.

<a id="s-21-5"></a>

## 21.5 Path Integral for the Maxwell Field

<sup>[▶ 26:25](https://www.youtube.com/watch?v=lpR4my-qfQA&t=1585s)</sup>

We now describe quickly how to quantize with the path integral. Many of the elements are familiar from before, so we only point out what is new in the Maxwell case.

**21.5.1 The Naive Gaussian Integral**

We go back to the original theory, without fixing the gauge first:

<a id="eq-21.19"></a>

```math
S_{\text{Max}} = - \frac{1}{4} \int d^{4} x \, F_{\mu \nu} F^{\mu \nu} . \qquad \text{(21.19)}
```

This is a free theory, and a free theory is supposed to be very simple: we write down the generating functional, from which we can in principle calculate all correlation functions. We integrate over all $`A_{\mu}`$ and add a source,

<a id="eq-21.20"></a>

```math
Z = \int DA_{\mu} \; e^{i S + i \int d^{4} x \, A_{\mu} J^{\mu}} . \qquad \text{(21.20)}
```

This $`J^{\mu}`$ has nothing to do with the electromagnetic current. It is just an external source, the variable of the generating functional with respect to which we take derivatives.

The integral is Gaussian, since the action is quadratic, and we know how to do Gaussian integrals. To do it we write the action in "matrix form",

<a id="eq-21.21"></a>

```math
S = \frac{1}{2} \int d^{4} x \, d^{4} y \; A_{\mu} ( x ) \, K_{0}^{\mu \nu} ( x - y ) \, A_{\nu} ( y ) , \qquad \text{(21.21)}
```

where the kernel is read off from [(21.19)](#eq-21.19) after integrating by parts:

<a id="eq-21.22"></a>

```math
K_{0}^{\mu \nu} ( x - y ) = \left( \partial^{2} \eta^{\mu \nu} - \partial^{\mu} \partial^{\nu} \right) \delta^{( 4 )} ( x - y ) . \qquad \text{(21.22)}
```

(The subscript $`0`$ is for the theory without gauge fixing; the derivatives act on $`x`$.) Naively, we can now write down the answer directly:

<a id="eq-21.23"></a>

```math
Z [ J ] = \# \, \exp \left[ - \frac{i}{2} \int d^{4} x \, d^{4} y \; J^{\mu} ( x ) \left( K_{0}^{- 1} \right)_{\mu \nu} ( x - y ) \, J^{\nu} ( y ) \right] , \qquad \text{(21.23)}
```

where $`\#`$ is some infinite number that we never care about. This is almost exactly what we did before: $`K_{0}`$ is the kernel of the Gaussian integral, one takes its inverse and contracts it with the sources. The only difference from the scalar or the spinor case is that, besides being a matrix in the function space of $`x`$ and $`y`$, the kernel is now also a matrix in the Lorentz indices $`\mu`$, $`\nu`$. Everything else is the same as before.

> [!NOTE]
> **Note by Claude.** The numerical factors of [(21.21)](#eq-21.21) and [(21.23)](#eq-21.23) are not as on the board. The board has $`S = - \tfrac{1}{2} \int d^{4} x \, A_{\mu} ( x ) K_{0}^{\mu \nu} ( x - y ) A_{\nu} ( y )`$ (the integral over $`y`$ was granted later, on a question) and $`Z [ J ] = \# \exp [ \, i \int d^{4} x \, d^{4} y \, J^{\mu} ( K_{0}^{- 1} )_{\mu \nu} J^{\nu} ]`$. Integrating $`- \tfrac{1}{4} F_{\mu \nu} F^{\mu \nu} = - \tfrac{1}{2} \partial_{\mu} A_{\nu} \partial^{\mu} A^{\nu} + \tfrac{1}{2} \partial_{\mu} A_{\nu} \partial^{\nu} A^{\mu}`$ by parts gives $`+ \tfrac{1}{2} A_{\mu} ( \partial^{2} \eta^{\mu \nu} - \partial^{\mu} \partial^{\nu} ) A_{\nu}`$, so with the kernel [(21.22)](#eq-21.22) of the board (and its momentum-space form [(21.24)](#eq-21.24)) the sign in [(21.21)](#eq-21.21) is plus; this is also how the board writes the gauge-fixed action [(21.33)](#eq-21.33) later. The factor $`- \tfrac{i}{2}`$ in [(21.23)](#eq-21.23) is the Gaussian formula [(10.27)](13a-lecture-10-notes.md#eq-10.27) of Lecture 10 with $`K \to - K`$. None of this matters for the argument that follows.

So it looks as if we have already solved the theory. But you should feel uneasy: when we quantized with the canonical method we had to go through some trouble. How can the path integral do it immediately? Trouble has to be conserved, whatever method one uses.

Conceptually, one should indeed suspect that something is wrong: we are overcounting, since in $`\int DA_{\mu}`$ we integrate over configurations that differ only by a gauge transformation. Whenever something is conceptually wrong, one should look for the mathematical problem, because a conceptual mistake is always reflected in some mathematical difficulty. That we integrate over more things than we should is not it: this only gives a bigger infinite constant, which we do not care about. A wrong sign somewhere would not matter either, because of the $`i`$ in the exponent. The problem is this:

**21.5.2 $`K_{0}`$ Is Not Invertible**

<sup>[▶ 34:23](https://www.youtube.com/watch?v=lpR4my-qfQA&t=2063s)</sup>

The reason is simple. Gauge freedom means that the action does not change when $`A_{\mu}`$ is transformed by an arbitrary function. Then the kernel is invariant under some transformation, which means that it must have an eigenvector with eigenvalue zero. And a matrix with a zero eigenvector is not invertible.

It is easiest to see this explicitly in momentum space, where

<a id="eq-21.24"></a>

```math
K_{0}^{\mu \nu} = k^{\mu} k^{\nu} - k^{2} \eta^{\mu \nu} = - k^{2} P_{T}^{\mu \nu} , \qquad \text{(21.24)}
```

with

<a id="eq-21.25"></a>

```math
P_{T}^{\mu \nu} = \eta^{\mu \nu} - \frac{k^{\mu} k^{\nu}}{k^{2}} , \qquad P_{T}^{\mu \nu} \, k_{\nu} = 0 . \qquad \text{(21.25)}
```

$`P_{T}^{\mu \nu}`$ is the **transverse projector**, the projector onto the directions perpendicular to $`k^{\mu}`$. The second relation is easy to check: contracting $`k_{\nu}`$ with the second term gives $`k^{2}`$, which cancels the $`k^{2}`$ downstairs and leaves $`k^{\mu}`$; contracting it with $`\eta^{\mu \nu}`$ also gives $`k^{\mu}`$; the two cancel. A projector onto the transverse space of course has a zero eigenvector. So $`K_{0}`$ is not invertible in momentum space, and then it is not invertible in coordinate space either.

With this understanding we can see at once that in coordinate space the eigenvector of zero eigenvalue is precisely a gauge transformation. Translated to coordinate space, $`k_{\nu}`$ becomes $`\partial_{\nu}`$. So for any function $`\lambda`$,

<a id="eq-21.26"></a>

```math
\int d^{4} y \; K_{0}^{\mu \nu} ( x - y ) \, \partial_{\nu} \lambda ( y ) = 0 . \qquad \text{(21.26)}
```

One can check this explicitly with [(21.22)](#eq-21.22): the first term gives $`\partial^{2} \partial^{\mu} \lambda`$ and the second gives $`\partial^{\mu} \partial^{2} \lambda`$, and they cancel. And $`\partial_{\nu} \lambda`$ is precisely a gauge transformation, $`A_{\nu} \to A_{\nu} + \partial_{\nu} \lambda`$. The gauge transformations are the eigenvectors of zero eigenvalue of the kernel. That is why it is not invertible.

**21.5.3 Restricting to a Section**

<sup>[▶ 39:09](https://www.youtube.com/watch?v=lpR4my-qfQA&t=2349s)</sup>

The way to fix this is simple. Remember the picture of the space of all configurations of $`A_{\mu}`$:

![Figure 21.1](images/notes-lec21-fig1.svg)

_Figure 21.1: The space of all configurations $`A_{\mu}`$. The configurations along each curve are related by gauge transformations and are equivalent; the line across the curves is a section (board at ▶ 43:05)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 43:05](images/notes-lec21-fig1.png)

</details>

The configurations along each of the trajectories are equivalent, and the physical configurations correspond to a section. $`K_{0}`$ is not invertible on the full space because it has zero eigenvectors along the direction of the trajectories. But if we restrict to a cross-section, this zero eigenvector no longer exists:

**$`K_{0}^{\mu \nu}`$ restricted to a section should be invertible.**

So we need to fix the gauge. We do this for the Lorentz gauge. One can do similar things for the Coulomb gauge, but the Lorentz gauge is the one we will always work with later, when we introduce interactions and discuss QED.

From the questions:

- Why is the zero eigenvector gone on a section? The $`\partial_{\mu} \lambda`$ parametrize the direction along a trajectory. If we restrict to a section, we are not allowed to move away from it; that direction is simply gone, and with it the zero eigenvector.
- Written precisely, the product of the kernel with a function is a convolution: one has to integrate over $`y`$, as in [(21.26)](#eq-21.26) and [(21.21)](#eq-21.21).
- Why does this issue arise only for gauge symmetries and not for other symmetries? A gauge symmetry is a local symmetry, and a local symmetry tells us that some degrees of freedom are really redundant: all the possible choices of $`\lambda ( x )`$ correspond to a trajectory in configuration space. A global symmetry is independent of the spacetime point. It just relates the configuration at one point of configuration space to the configurations at some other points; it does not change the number of degrees of freedom, and it does not correspond to a trajectory of equivalent configurations.

<a id="s-21-6"></a>

## 21.6 Fixing the Gauge in the Path Integral

<sup>[▶ 43:29](https://www.youtube.com/watch?v=lpR4my-qfQA&t=2609s)</sup>

**21.6.1 Inserting a Delta Function**

In the path integral, fixing the gauge is in principle straightforward: we insert a delta function for the gauge condition. For the Lorentz gauge,

<a id="eq-21.27"></a>

```math
Z = \int DA_{\mu} \; \prod_{x} \delta \big( \partial_{\mu} A^{\mu} ( x ) \big) \; e^{i S_{\text{Max}} + i \int A \cdot J} . \qquad \text{(21.27)}
```

There is a delta function at each point $`x`$, and we take the product over all points: this is a delta function in function space. It restricts the integral to a cross-section.

**Note.** One has to be a little more careful here. What we really want is to restrict $`A_{\mu}`$ to some cross-section, that is, to insert $`\delta ( A_{\mu} - A_{\mu}^{\text{fixed}} )`$, where $`A_{\mu}^{\text{fixed}}`$ is the gauge-fixed configuration. But for the Lorentz gauge we normally cannot solve the gauge condition, so we do not know how to write $`A_{\mu}^{\text{fixed}}`$ explicitly; that is why we insert $`\delta ( \partial_{\mu} A^{\mu} )`$ instead. Going from one to the other there is in principle a non-trivial Jacobian, since $`\partial_{\mu} A^{\mu}`$ is a non-trivial function of $`A_{\mu}`$ in function space:

<a id="eq-21.28"></a>

```math
\prod_{x} \delta \big( \partial_{\mu} A^{\mu} ( x ) \big) = \text{Jacobian} \times \delta \big( A_{\mu} - A_{\mu}^{\text{fixed}} \big) . \qquad \text{(21.28)}
```

Remember the formula

<a id="eq-21.29"></a>

```math
\delta ( f ( x ) ) = \frac{\delta ( x - x_{0} )}{| f' ( x_{0} ) |} , \qquad \text{(21.29)}
```

where $`x_{0}`$ is the solution of $`f ( x ) = 0`$. The factor $`1 / | f' ( x_{0} ) |`$ is the Jacobian that appears when a delta function is converted; with several variables it becomes a Jacobian determinant. To find it, one takes the derivative of the function inside the delta function. But $`\partial_{\mu} A^{\mu}`$ is linear in $`A_{\mu}`$, so its derivative is independent of $`A_{\mu}`$. Something independent of $`A_{\mu}`$ in function space is just a constant: the Jacobian in [(21.28)](#eq-21.28) is an infinite number, and infinite numbers we always throw away. So we can indeed write [(21.27)](#eq-21.27).

Now we have to evaluate [(21.27)](#eq-21.27). This is still not easy, for the same reason: we do not know how to solve the gauge condition explicitly.

**21.6.2 The Faddeev–Popov Method**

<sup>[▶ 49:15](https://www.youtube.com/watch?v=lpR4my-qfQA&t=2955s)</sup>

We use two tricks to convert [(21.27)](#eq-21.27) into something manageable. Applying them to the Maxwell theory is like killing a little bird with a big cannon. It works here, but the genuine use of the method is in non-Abelian gauge theories: for the quantization of Yang–Mills theory it becomes essential, because quantizing with other methods is very complicated there.

The method is called the **Faddeev–Popov method**. It was invented in the 1960s by two physicists of the former Soviet Union, Faddeev and Popov, and there is a story behind it. What they wanted to quantize was not the Maxwell theory but the non-Abelian Yang–Mills theory, which later became the Standard Model of particle physics (the electroweak theory, QCD). At that time, however, Yang–Mills theory was a small corner of mathematical physics that nobody cared about, and nobody paid attention to the method. Then, in 1971, 't Hooft, a graduate student in his twenties, used it to quantize the non-Abelian gauge theory coupled to the Higgs field. Before that, people had thought that this theory was inconsistent. It was a triumph, for which 't Hooft later got a Nobel Prize. When 't Hooft's work came out, nobody in the US could understand it; not even Weinberg, who had written down the electroweak theory that 't Hooft quantized. There was only one person in the US who could: an assistant professor at Stony Brook. When he started there, he had asked the big shot at Stony Brook, the Nobel Prize winner C. N. Yang, who had invented Yang–Mills theory, what he should do for his research, and Yang had said: maybe you can look at this Faddeev–Popov stuff. So he became the person everybody went to, because he really understood the story. (Of course, he also did other good work.)

**First trick.** We modify the Lorentz gauge condition a little. Rather than $`\partial_{\mu} A^{\mu} = 0`$, we impose the gauge

<a id="eq-21.30"></a>

```math
\partial_{\mu} A^{\mu} = B ( x ) , \qquad \delta ( \partial_{\mu} A^{\mu} ) \to \delta \big( \partial_{\mu} A^{\mu} - B ( x ) \big) , \qquad \text{(21.30)}
```

with some arbitrary function $`B ( x )`$. The condition $`\partial_{\mu} A^{\mu} = 0`$ picks a section in Figure 21.1; an arbitrary function $`B ( x )`$ just picks some other section. It is still a section, so which $`B ( x )`$ we choose does not matter. This is the first non-trivial step.

**Second trick.** Since $`B ( x )`$ does not matter, we can integrate over it, with whatever measure we want. We call $`Z [ J , B ]`$ the original $`Z [ J ]`$ with the gauge condition replaced as in [(21.30)](#eq-21.30), and replace

<a id="eq-21.31"></a>

```math
\begin{aligned} Z [ J ] \to & \int DB ( x ) \, \exp \left( - \frac{i \xi}{2} \int d^{4} x \, B^{2} ( x ) \right) Z [ J , B ] \\ &= \int DB \, DA_{\mu} \; \delta \big( \partial_{\mu} A^{\mu} - B ( x ) \big) \, \exp \left[ i S - \frac{i \xi}{2} \int B^{2} + i \int J \cdot A \right] \\ &= \int DA_{\mu} \, \exp \left[ i S_{\xi} + i \int J \cdot A \right] . \end{aligned} \qquad \text{(21.31)}
```

Since $`Z [ J , B ]`$ is supposed not to depend on $`B`$, the only thing the integral over $`B`$ does is to give an infinite constant, which again we do not care about. But it is very useful. In the second line $`B`$ appears very simply in the delta function, so we can use the delta function to do the integral over $`B`$. The result is the last line, with a new action

<a id="eq-21.32"></a>

```math
S_{\xi} = S_{\text{Max}} - \frac{\xi}{2} \int d^{4} x \, ( \partial_{\mu} A^{\mu} )^{2} . \qquad \text{(21.32)}
```

This is the reason for the weight with $`B^{2}`$: after the $`B`$ integral we get something quadratic. And $`S_{\xi}`$ is precisely the action [(21.1)](#eq-21.1) that we used in the canonical quantization. We have now also derived it from the path integral.

The story is trivial here, a cannon for a little bird, because for the Maxwell theory the Jacobian of [(21.28)](#eq-21.28) is trivial: it is a constant. For a non-Abelian gauge theory, such as the electroweak theory or QCD, this Jacobian is highly non-trivial, and part of the Faddeev–Popov trick is how to treat it. We do not have to do that here; our story is much simpler.

<a id="s-21-7"></a>

## 21.7 The Feynman Propagator of the Maxwell Field

<sup>[▶ 59:22](https://www.youtube.com/watch?v=lpR4my-qfQA&t=3562s)</sup>

The path integral [(21.31)](#eq-21.31) is again Gaussian, and now its kernel is invertible. We know this already at least for $`\xi = 1`$, where the action is [(21.3)](#eq-21.3). We write

<a id="eq-21.33"></a>

```math
S_{\xi} = \frac{1}{2} \int d^{4} x \, d^{4} y \; A_{\mu} ( x ) \, K_{\xi}^{\mu \nu} ( x - y ) \, A_{\nu} ( y ) , \qquad \text{(21.33)}
```

where $`K_{\xi}^{\mu \nu}`$ is whatever one gets from [(21.32)](#eq-21.32). Then

<a id="eq-21.34"></a>

```math
Z = \text{const} \times \exp \left[ - \frac{i}{2} \int d^{4} x \, d^{4} y \; J^{\mu} ( x ) \left( K_{\xi}^{- 1} \right)_{\mu \nu} ( x - y ) \, J^{\nu} ( y ) \right] , \qquad \text{(21.34)}
```

and, as before, the inverse of the kernel gives the Feynman function of the two gauge fields:

<a id="eq-21.35"></a>

```math
S_{\mu \nu}^{( F )} ( x - y ) = \langle 0 | \, T A_{\mu} ( x ) A_{\nu} ( y ) \, | 0 \rangle = i \left( K_{\xi}^{- 1} \right)_{\mu \nu} ( x - y ) . \qquad \text{(21.35)}
```

We do not go into the details here; the story is straightforward, and you are urged to check it yourself: write down $`K_{\xi}^{\mu \nu}`$ and then its inverse. We just write down the answer, which we will use later in the Feynman diagram calculations. In momentum space,

<a id="eq-21.36"></a>

```math
\begin{aligned} S_{\mu \nu}^{( F )} ( k ) &= \frac{- i}{k^{2} - i \epsilon} \left( \eta_{\mu \nu} + \left( \frac{1}{\xi} - 1 \right) \frac{k_{\mu} k_{\nu}}{k^{2}} \right) \\ &= \frac{- i}{k^{2} - i \epsilon} \left[ P_{\mu \nu}^{T} + \frac{1}{\xi} \, P_{\mu \nu}^{L} \right] , \end{aligned} \qquad \text{(21.36)}
```

(remember that the field is massless) where $`P_{\mu \nu}^{T}`$ is the transverse projector [(21.25)](#eq-21.25) and $`P_{\mu \nu}^{L}`$ is the **longitudinal projector**,

<a id="eq-21.37"></a>

```math
P_{\mu \nu}^{L} \equiv \frac{k_{\mu} k_{\nu}}{k^{2}} . \qquad \text{(21.37)}
```

The answer is very simple.

> [!NOTE]
> **Note by Claude.** [(21.34)](#eq-21.34)–[(21.36)](#eq-21.36) differ from the board in two ways. (a) Numerical factors: the board has $`Z = \text{const} \, \exp [ \, i \int d^{4} x \, d^{4} y \, J^{\mu} ( K_{\xi}^{- 1} )_{\mu \nu} J^{\nu} ]`$ and $`( K_{\xi}^{- 1} )_{\mu \nu} = S_{\mu \nu}^{( F )} ( x - y ) = \langle 0 | T A_{\mu} ( x ) A_{\nu} ( y ) | 0 \rangle`$, and calls the right-hand side of [(21.36)](#eq-21.36) $`( K_{\xi}^{- 1} )_{\mu \nu}`$. With [(21.33)](#eq-21.33) the Gaussian integral gives the factor $`- \tfrac{i}{2}`$, and two derivatives $`\tfrac{1}{i} \tfrac{\delta}{\delta J}`$ then give $`i K_{\xi}^{- 1}`$ (compare [(10.31)](13a-lecture-10-notes.md#eq-10.31) of Lecture 10, where the kernel has the opposite sign); the $`- i`$ in front of [(21.36)](#eq-21.36) is as on the board. (b) The board has $`( \xi - 1 )`$ and $`\xi \, P_{\mu \nu}^{L}`$ where [(21.36)](#eq-21.36) has $`( \tfrac{1}{\xi} - 1 )`$ and $`\tfrac{1}{\xi} P_{\mu \nu}^{L}`$. From [(21.32)](#eq-21.32), $`K_{\xi}^{\mu \nu} ( x - y ) = ( \partial^{2} \eta^{\mu \nu} + ( \xi - 1 ) \partial^{\mu} \partial^{\nu} ) \, \delta^{( 4 )} ( x - y )`$, which in momentum space is $`- k^{2} ( P_{T}^{\mu \nu} + \xi P_{L}^{\mu \nu} )`$. Since $`P_{T}`$ and $`P_{L}`$ are projectors with $`P_{T} + P_{L} = \eta`$ and $`P_{T} P_{L} = 0`$, the inverse is $`- \tfrac{1}{k^{2}} ( P^{T}_{\mu \nu} + \tfrac{1}{\xi} P^{L}_{\mu \nu} )`$. The form on the board is the propagator one gets when the gauge-fixing term is written $`- \tfrac{1}{2 \xi} ( \partial_{\mu} A^{\mu} )^{2}`$ instead of the $`- \tfrac{\xi}{2} ( \partial_{\mu} A^{\mu} )^{2}`$ of [(21.1)](#eq-21.1) and of [problem set 11](59-problem-set-11.md). For $`\xi = 1`$, the value used in the rest of the course, the two agree.

**Remarks**

<sup>[▶ 1:04:00](https://www.youtube.com/watch?v=lpR4my-qfQA&t=3840s)</sup>

1. **$`\xi = 1`$.** The second term of the first line of [(21.36)](#eq-21.36) vanishes, and we just have

<a id="eq-21.38"></a>

```math
S_{\mu \nu}^{( F )} ( k ) = \frac{- i \, \eta_{\mu \nu}}{k^{2} - i \epsilon} . \qquad \text{(21.38)}
```

   This is exactly what we expect from [(21.3)](#eq-21.3): essentially the $`1 / k^{2}`$ propagator of a massless particle, with $`\eta_{\mu \nu}`$ from the Lorentzian signature.

   The other special case is the propagator that is proportional to the transverse projector alone, $`- i P_{\mu \nu}^{T} / ( k^{2} - i \epsilon )`$. Remember that the kernel of the original Maxwell action is not invertible. Here we do things in a different order: we first fix the gauge with a parameter for which the kernel can be inverted, invert, and only then take the parameter to the special value. That still works, because we have already fixed the gauge.

2. **The Wick theorem for $`A_{\mu}`$ immediately follows** from [(21.34)](#eq-21.34), just as in the case of the scalars and of the fermions: one contracts the fields in pairs, and each contraction gives a Feynman function [(21.35)](#eq-21.35).

> [!NOTE]
> **Note by Claude.** For the second special case of remark 1 the board has "$`\xi = 0`$", which is where its form of the propagator ($`P^{T} + \xi P^{L}`$) becomes transverse, and the lecture says that one inverts at non-zero $`\xi`$ and then sets $`\xi = 0`$. With the action [(21.1)](#eq-21.1) and the propagator [(21.36)](#eq-21.36) the transverse propagator is the limit $`\xi \to \infty`$: there the weight $`\exp ( - \tfrac{i \xi}{2} \int B^{2} )`$ in [(21.31)](#eq-21.31) lets only $`B = 0`$ contribute, which is the gauge $`\partial_{\mu} A^{\mu} = 0`$ itself. The value $`\xi = 0`$ of [(21.1)](#eq-21.1) is the original Maxwell action, and [(21.36)](#eq-21.36) shows its kernel failing to be invertible: the longitudinal part grows like $`1 / \xi`$.

From the questions:

- The path integral approach and the canonical approach are completely equivalent for the vector field, and it is not difficult to show.
- Why does the answer come out in terms of projectors? By definition the Feynman function [(21.35)](#eq-21.35) is symmetric in $`\mu`$ and $`\nu`$, because under the time ordering the two fields can be exchanged. So in its Lorentz indices it must be a combination of symmetric tensors, and since $`k_{\mu}`$ is the only vector there is, these have to be built from $`\eta_{\mu \nu}`$ and $`k_{\mu}`$. The transverse and the longitudinal projector are just the tensors one can build in this way.
- The parameter $`\xi`$, which gives a family of actions, is not the residual gauge freedom. One can show that the physics is independent of $`\xi`$; it can be taken to have any value.

<a id="s-21-8"></a>

## 21.8 Interacting Theories and Vacuum Correlation Functions

<sup>[▶ 1:09:05](https://www.youtube.com/watch?v=lpR4my-qfQA&t=4145s)</sup>

3. **Now consider an interacting theory of $`A_{\mu}`$, $`\psi`$, $`\phi`$**: the Maxwell field, some Dirac field, some scalar field, or several of them. For any such theory we know how to compute the vacuum correlation functions; what we did before carries over at once. We write $`\Phi`$ for all the fields, $`X`$ for a product of them, and, as always, $`| \Omega \rangle`$ for the vacuum of the interacting theory:

<a id="eq-21.39"></a>

```math
\frac{\langle \Omega | \, T X \, | \Omega \rangle}{\langle \Omega | \Omega \rangle} = \frac{\int D \Phi \; X \, e^{i S [ \Phi ]}}{\int D \Phi \; e^{i S}} = \frac{\langle 0 | \, T X \, e^{i S_{I}} \, | 0 \rangle}{\langle 0 | \, T e^{i S_{I}} \, | 0 \rangle} . \qquad \text{(21.39)}
```

   In the last step this is rewritten in terms of the free theory, with $`S_{I}`$ the interacting part of the action.

4. **Feynman diagrams and Feynman rules follow**, by the same procedure as before, for any interacting theory.

This sounds a little too simple. We have used only the action [(21.32)](#eq-21.32), and we have not done what was promised for the problem set. The action [(21.32)](#eq-21.32) leads to the equation

<a id="eq-21.40"></a>

```math
\partial^{2} ( \partial_{\mu} A^{\mu} ) = 0 , \qquad \text{(21.40)}
```

and one still has to impose the boundary conditions that enforce $`\partial_{\mu} A^{\mu} = 0`$. Here we seem not to do anything like that, and we also seem not to fix the residual gauge freedom. Why not?

We do not have to, because here we are only interested in calculating **vacuum** correlation functions, and the vacuum is automatically a physical state, as you will see in [problem set 11](59-problem-set-11.md). In the vacuum all the unphysical degrees of freedom decouple automatically, and one does not have to worry about them. If one is interested in excited states, then one has to go through exactly the same kind of procedure as in the problem set to get rid of the unphysical states. But since we are computing a special class of physical quantities, what we have done is already enough; the other subtleties do not arise.

From the questions: when the interaction has several couplings, one does the same thing as before and expands in $`S_{I}`$; whatever is in $`S_{I}`$ is treated together. Normally we assume that all the couplings in $`S_{I}`$ are of the same order. In special situations one may want to expand in some couplings and not in others; that depends on the situation.

<a id="s-21-9"></a>

## 21.9 Summary and Outlook

<sup>[▶ 1:14:55](https://www.youtube.com/watch?v=lpR4my-qfQA&t=4495s)</sup>

This concludes our discussion of the quantization of the Maxwell theory. We have quantized it in the Coulomb gauge, where we saw the two degrees of freedom of the photon; we have done the canonical quantization in the Lorentz gauge, which you will finish in the problem set; and we have discussed how to treat the theory in the path integral, so that we can calculate correlation functions of the kind [(21.39)](#eq-21.39).

Now we have all the tools we need, and finally we can tackle **QED**: the theory of the photon and the electron, in which $`A_{\mu}`$ and $`\psi`$ interact with each other. We will consider physical processes in this theory, starting next time.

---

[← Lecture 20 Notes](23a-lecture-20-notes.md) · [Contents](00-contents.md) · [Lecture 21: transcript](24-lecture-21-quantum-maxwell-theory-continued.md) · [Lecture 22 Notes →](25a-lecture-22-notes.md)
